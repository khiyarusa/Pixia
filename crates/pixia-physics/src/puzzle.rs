//! Deterministic grid puzzle simulation (stage 22), separate from the
//! physics tick: push blocks (Sokoban-like), latching switches and gated
//! doors, undo stack, restart, stars and a bounded BFS solver.
use std::collections::{BTreeSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuzzleDef {
    pub width: usize,
    pub height: usize,
    pub walls: Vec<bool>,
    pub targets: Vec<bool>,
    pub switches: Vec<bool>,
    pub doors: Vec<bool>,
    pub player: (i32, i32),
    /// Blocks in stable entity order (state keeps the same order).
    pub blocks: Vec<(i32, i32)>,
}

impl PuzzleDef {
    pub fn idx(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return None;
        }
        Some(y as usize * self.width + x as usize)
    }

    pub fn cell(&self, x: i32, y: i32) -> usize {
        y as usize * self.width + x as usize
    }

    pub fn is_wall(&self, x: i32, y: i32) -> bool {
        match self.idx(x, y) {
            Some(index) => self.walls[index],
            None => true,
        }
    }

    pub fn switch_count(&self) -> usize {
        self.switches.iter().filter(|value| **value).count()
    }

    pub fn target_count(&self) -> usize {
        self.targets.iter().filter(|value| **value).count()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuzzleState {
    pub player: (i32, i32),
    pub blocks: Vec<(i32, i32)>,
    /// Latched switch cells (indexed by cell) — once pressed stays pressed.
    pub latched: Vec<bool>,
}

#[derive(Debug, Clone)]
pub struct PuzzleGame {
    def: PuzzleDef,
    initial: PuzzleState,
    pub state: PuzzleState,
    undo_stack: Vec<PuzzleState>,
    pub moves: u32,
    pub solved: bool,
    switch_total: usize,
    target_total: usize,
}

impl PuzzleGame {
    pub fn new(def: PuzzleDef) -> Self {
        let initial = PuzzleState {
            player: def.player,
            blocks: def.blocks.clone(),
            latched: vec![false; def.width * def.height],
        };
        let switch_total = def.switch_count();
        let target_total = def.target_count();
        let mut game = Self {
            def,
            initial: initial.clone(),
            state: initial,
            undo_stack: Vec::with_capacity(128),
            moves: 0,
            solved: false,
            switch_total,
            target_total,
        };
        game.solved = game.compute_solved();
        game
    }

    pub fn def(&self) -> &PuzzleDef {
        &self.def
    }

    pub fn doors_open(&self) -> bool {
        if self.switch_total == 0 {
            return true;
        }
        self.def
            .switches
            .iter()
            .enumerate()
            .all(|(index, is_switch)| !*is_switch || self.state.latched[index])
    }

    fn block_blocks(&self, x: i32, y: i32) -> Option<usize> {
        self.state.blocks.iter().position(|cell| *cell == (x, y))
    }

    pub fn block_on_target(&self, block_index: usize) -> bool {
        let (x, y) = self.state.blocks[block_index];
        let mut on_target = false;
        if let Some(index) = self.def.idx(x, y) {
            on_target = self.def.targets[index];
        }
        on_target
    }

    pub fn block_on_switch(&self, block_index: usize) -> bool {
        let (x, y) = self.state.blocks[block_index];
        match self.def.idx(x, y) {
            Some(index) => self.def.switches[index],
            None => false,
        }
    }

    fn compute_solved(&self) -> bool {
        if self.target_total == 0 {
            return false;
        }
        self.def
            .targets
            .iter()
            .enumerate()
            .all(|(index, is_target)| {
                if !*is_target {
                    return true;
                }
                let y = (index / self.def.width) as i32;
                let x = (index % self.def.width) as i32;
                self.state.blocks.contains(&(x, y))
            })
    }

    /// Requires: unit cardinal direction. Ensures: on true, state changed,
    /// previous state is on the undo stack and moves incremented.
    pub fn try_move(&mut self, dx: i32, dy: i32) -> bool {
        if self.solved || (dx == 0 && dy == 0) || dx.abs() + dy.abs() != 1 {
            return false;
        }
        let (px, py) = self.state.player;
        let next = (px + dx, py + dy);
        if self.def.is_wall(next.0, next.1) {
            return false;
        }
        let doors_open = self.doors_open();
        let mut next_state = self.state.clone();
        if let Some(door_index) = self.def.idx(next.0, next.1) {
            if self.def.doors[door_index] && !doors_open {
                return false;
            }
        }
        if let Some(block_index) = self.block_blocks(next.0, next.1) {
            let beyond = (next.0 + dx, next.1 + dy);
            if self.def.is_wall(beyond.0, beyond.1) {
                return false;
            }
            let Some(beyond_index) = self.def.idx(beyond.0, beyond.1) else {
                return false;
            };
            if self.def.doors[beyond_index] && !doors_open {
                return false;
            }
            if self.state.blocks.contains(&beyond) {
                return false;
            }
            next_state.blocks[block_index] = beyond;
            if self.def.switches[beyond_index] {
                next_state.latched[beyond_index] = true;
            }
        }
        if let Some(index) = self.def.idx(next.0, next.1) {
            if self.def.switches[index] {
                next_state.latched[index] = true;
            }
        }
        next_state.player = next;
        self.undo_stack.push(self.state.clone());
        self.state = next_state;
        self.moves = self.moves.saturating_add(1);
        self.solved = self.compute_solved();
        true
    }

    /// Requires: none. Ensures: on true, previous state popped and moves
    /// decremented; solved recomputed.
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo_stack.pop() else {
            return false;
        };
        self.state = previous;
        self.moves = self.moves.saturating_sub(1);
        self.solved = self.compute_solved();
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Restores the level start and clears the undo stack.
    pub fn reset(&mut self) {
        self.state = self.initial.clone();
        self.undo_stack.clear();
        self.moves = 0;
        self.solved = self.compute_solved();
    }

    /// 1..=3 stars from moves vs. the level par.
    pub fn stars(&self, par_moves: u32) -> u32 {
        let par = par_moves.max(1);
        if self.moves <= par {
            3
        } else if self.moves <= par + 4 {
            2
        } else {
            1
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SolverKey {
    player: (i32, i32),
    blocks: Vec<(i32, i32)>,
    latched: Vec<bool>,
}

/// Bounded BFS returning one shortest move sequence (stage 22).
pub fn solve_puzzle_path(def: &PuzzleDef, max_states: usize) -> Result<Vec<(i32, i32)>, String> {
    if def.target_count() == 0 {
        return Err("level has no targets".to_string());
    }
    let initial = PuzzleState {
        player: def.player,
        blocks: def.blocks.clone(),
        latched: vec![false; def.width * def.height],
    };
    let key_of = |state: &PuzzleState| -> SolverKey {
        let mut blocks = state.blocks.clone();
        blocks.sort_unstable();
        SolverKey {
            player: state.player,
            blocks,
            latched: state.latched.clone(),
        }
    };
    struct Node {
        state: PuzzleState,
        parent: Option<usize>,
        mv: (i32, i32),
    }
    let mut nodes = vec![Node {
        state: initial.clone(),
        parent: None,
        mv: (0, 0),
    }];
    let mut seen = BTreeSet::new();
    seen.insert(key_of(&initial));
    let mut queue = VecDeque::new();
    queue.push_back(0_usize);
    let mut expanded = 0_usize;
    while let Some(node_index) = queue.pop_front() {
        let state = nodes[node_index].state.clone();
        let mut game = PuzzleGame::new(def.clone());
        game.state = state.clone();
        if game.compute_solved() {
            let mut moves = Vec::new();
            let mut current = Some(node_index);
            while let Some(index) = current {
                let node = &nodes[index];
                if node.parent.is_some() {
                    moves.push(node.mv);
                }
                current = node.parent;
            }
            moves.reverse();
            return Ok(moves);
        }
        expanded += 1;
        if expanded > max_states {
            return Err(format!(
                "solvability check stopped after {max_states} explored states"
            ));
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let mut next = PuzzleGame::new(def.clone());
            next.state = state.clone();
            next.undo_stack.clear();
            next.solved = false;
            if !next.try_move(dx, dy) {
                continue;
            }
            let key = key_of(&next.state);
            if seen.insert(key) {
                let child = nodes.len();
                nodes.push(Node {
                    state: next.state,
                    parent: Some(node_index),
                    mv: (dx, dy),
                });
                queue.push_back(child);
            }
        }
    }
    Err("level is unsolvable: no sequence of moves places all blocks on targets".to_string())
}

/// Bounded BFS: returns the minimum number of moves to solve the level, or a
/// readable warning when unsolvable within `max_states`.
pub fn solve_puzzle(def: &PuzzleDef, max_states: usize) -> Result<u32, String> {
    solve_puzzle_path(def, max_states).map(|moves| moves.len() as u32)
}

const SCENE_TILE_WALL: u16 = 6;
const SCENE_TILE_TARGET: u16 = 8;
const SCENE_TILE_SWITCH: u16 = 9;
const SCENE_CELL: f32 = 32.0;

/// Extracts a puzzle definition straight from an IR scene (editor warning
/// path, stage 22) using the same tags/tiles as the baked runtime.
pub fn scene_puzzle_def(scene: &pixia_ir::Scene) -> Option<PuzzleDef> {
    let width = (scene.size.width as f32 / SCENE_CELL).round() as i32;
    let height = (scene.size.height as f32 / SCENE_CELL).round() as i32;
    if width <= 0 || height <= 0 || width > 64 || height > 64 {
        return None;
    }
    let (w, h) = (width as usize, height as usize);
    let mut def = PuzzleDef {
        width: w,
        height: h,
        walls: vec![false; w * h],
        targets: vec![false; w * h],
        switches: vec![false; w * h],
        doors: vec![false; w * h],
        player: (0, 0),
        blocks: Vec::new(),
    };
    let mut has_actor = false;
    for entity in &scene.entities {
        let Some(transform) = entity.components.iter().find_map(|component| {
            if let pixia_ir::Component::Transform(transform) = component {
                Some(transform)
            } else {
                None
            }
        }) else {
            continue;
        };
        let cx = (transform.x / SCENE_CELL).floor() as i32;
        let cy = (transform.y / SCENE_CELL).floor() as i32;
        if entity
            .components
            .iter()
            .any(|component| matches!(component, pixia_ir::Component::GridMotor(_)))
        {
            def.player = (cx, cy);
            has_actor = true;
        }
        let tags = entity
            .components
            .iter()
            .find_map(|component| {
                if let pixia_ir::Component::Tag(tag) = component {
                    Some(tag.tags.clone())
                } else {
                    None
                }
            })
            .unwrap_or_default();
        if tags.iter().any(|tag| tag == "puzzleBlock") {
            def.blocks.push((cx, cy));
        }
        if tags.iter().any(|tag| tag == "puzzleDoor") {
            if let Some(index) = def.idx(cx, cy) {
                def.doors[index] = true;
            }
        }
    }
    if !has_actor {
        return None;
    }
    for layer in &scene.layers {
        if layer.kind == pixia_ir::TileLayerKind::Collision {
            continue;
        }
        for cell in layer.iter_cells() {
            let Some(index) = def.idx(cell.x as i32, cell.y as i32) else {
                continue;
            };
            match cell.tile {
                SCENE_TILE_WALL => def.walls[index] = true,
                SCENE_TILE_TARGET => def.targets[index] = true,
                SCENE_TILE_SWITCH => def.switches[index] = true,
                _ => {}
            }
        }
    }
    Some(def)
}

/// Bounded solvability warnings for every puzzle scene in a project
/// (stage 22): unsolvable levels, missing targets and impossible par values.
pub fn puzzle_warnings(project: &pixia_ir::Project) -> Vec<String> {
    let mut warnings = Vec::new();
    for scene in &project.scenes {
        let Some(def) = scene_puzzle_def(scene) else {
            continue;
        };
        match solve_puzzle(&def, 200_000) {
            Ok(min_moves) => {
                let par = scene
                    .entities
                    .iter()
                    .flat_map(|entity| entity.components.iter())
                    .find_map(|component| match component {
                        pixia_ir::Component::GridMotor(motor) => Some(motor.par_moves),
                        _ => None,
                    })
                    .unwrap_or(20);
                if par > 0 && min_moves > par {
                    warnings.push(format!(
                        "scene '{}': puzzle par {par} moves but the shortest solution needs {min_moves}",
                        scene.name
                    ));
                }
            }
            Err(message) => warnings.push(format!("scene '{}': puzzle {message}", scene.name)),
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(width: usize, height: usize, walls: &[(i32, i32)]) -> PuzzleDef {
        let mut wall_cells = vec![false; width * height];
        for &(x, y) in walls {
            if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
                wall_cells[y as usize * width + x as usize] = true;
            }
        }
        PuzzleDef {
            width,
            height,
            walls: wall_cells,
            targets: vec![false; width * height],
            switches: vec![false; width * height],
            doors: vec![false; width * height],
            player: (0, 0),
            blocks: Vec::new(),
        }
    }

    #[test]
    fn push_block_onto_target_wins_and_undo_restores() {
        let mut level = def(4, 3, &[]);
        level.player = (0, 1);
        level.blocks = vec![(1, 1)];
        let target_cell = level.cell(2, 1);
        level.targets[target_cell] = true;
        let mut game = PuzzleGame::new(level.clone());
        assert!(!game.solved);
        assert_eq!(game.moves, 0);
        assert!(game.try_move(1, 0));
        assert!(game.solved);
        assert_eq!(game.moves, 1);
        assert!(game.block_on_target(0));
        assert_eq!(game.stars(1), 3);
        assert!(game.undo());
        assert!(!game.solved);
        assert_eq!(game.moves, 0);
        assert_eq!(game.state.blocks, vec![(1, 1)]);
        assert!(game.try_move(1, 0));
        game.reset();
        assert!(!game.solved);
        assert_eq!(game.moves, 0);
        assert!(!game.can_undo());
        assert_eq!(game.state.blocks, vec![(1, 1)]);
    }

    #[test]
    fn wall_and_second_block_prevent_push() {
        let mut level = def(4, 3, &[(3, 1), (1, 0), (0, 2)]);
        level.player = (0, 1);
        level.blocks = vec![(1, 1), (2, 1)];
        let mut game = PuzzleGame::new(level);
        assert!(!game.try_move(1, 0));
        assert!(!game.try_move(0, 1));
        assert_eq!(game.moves, 0);
        assert!(!game.undo());
        assert!(!game.try_move(0, 0));
        assert!(!game.try_move(2, 0));
    }

    #[test]
    fn switch_latches_and_opens_gated_door() {
        let mut level = def(5, 1, &[]);
        level.player = (0, 0);
        let switch_cell = level.cell(1, 0);
        let door_cell = level.cell(3, 0);
        let target_cell = level.cell(4, 0);
        level.switches[switch_cell] = true;
        level.doors[door_cell] = true;
        level.targets[target_cell] = true;
        level.blocks = vec![(2, 0)];
        let mut game = PuzzleGame::new(level);
        assert!(!game.doors_open());
        assert!(game.try_move(1, 0));
        assert!(game.doors_open());
        assert!(game.state.latched[game.def.cell(1, 0)]);
        // Block at 2,0 is pushed onto target 4,0 via the now-open door at 3,0.
        assert!(game.try_move(1, 0));
        assert!(!game.solved);
        assert!(game.try_move(1, 0));
        assert!(game.solved);
        assert_eq!(game.moves, 3);
    }

    #[test]
    fn solver_finds_minimum_and_reports_unsolvable() {
        let mut solvable = def(4, 3, &[]);
        solvable.player = (0, 1);
        solvable.blocks = vec![(1, 1)];
        let target_cell = solvable.cell(2, 1);
        solvable.targets[target_cell] = true;
        assert_eq!(solve_puzzle(&solvable, 1_000), Ok(1));

        let mut unsolvable = def(3, 1, &[(2, 0)]);
        unsolvable.player = (0, 0);
        unsolvable.blocks = vec![(1, 0)];
        let target_cell = unsolvable.cell(2, 0);
        unsolvable.targets[target_cell] = true;
        assert!(solve_puzzle(&unsolvable, 1_000)
            .unwrap_err()
            .contains("unsolvable"));

        let empty = def(2, 2, &[]);
        assert_eq!(
            solve_puzzle(&empty, 10).unwrap_err(),
            "level has no targets"
        );
    }

    #[test]
    fn solver_respects_state_budget() {
        let mut level = def(6, 4, &[]);
        level.player = (0, 1);
        level.blocks = vec![(1, 1), (3, 2)];
        let first = level.cell(4, 1);
        let second = level.cell(4, 2);
        level.targets[first] = true;
        level.targets[second] = true;
        assert!(solve_puzzle(&level, 2)
            .unwrap_err()
            .contains("explored states"));
    }
}
