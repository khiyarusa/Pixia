# 14 — Deep specification: catalogues

Single source of truth for commands, behaviours, components, agent tools
and shortcuts. Code, help (stage 52) and agent schemas generate from or
check against this catalogue; drift is a CI failure from the stage that
introduces each item.

## Command catalogue

| Command | Payload | Ensures | Inverse |
|---------|---------|---------|---------|
| `CreateEntity` | scene, prefab?, transform | entity exists, id fresh | `DeleteEntity` |
| `DeleteEntity` | entity id | entity gone, refs cleaned/warned | `CreateEntity(snapshot)` |
| `MoveEntity` | id, x, y | transform updated | `MoveEntity(old)` |
| `SetTransform` | id, fields | transform updated | `SetTransform(old)` |
| `AddComponent` | id, component | component present, valid | `RemoveComponent` |
| `RemoveComponent` | id, kind | component absent | `AddComponent(snapshot)` |
| `SetComponentField` | id, kind, field, value | field = value, range-checked | `SetComponentField(old)` |
| `PaintTiles` | layer, cells[], tile | cells painted, autotile updated | `PaintTiles(old cells)` |
| `FillTiles` | layer, region, tile | region filled | `PaintTiles(old cells)` |
| `CreateScene` | name, settings | scene exists | `DeleteScene` |
| `DeleteScene` | scene id (confirm if non-empty) | scene gone | `CreateScene(snapshot)` |
| `DuplicateScene` | scene id | copy with fresh ids, refs remapped | `DeleteScene(copy)` |
| `AttachBehaviour` | entity, behaviour | behaviour attached | `DetachBehaviour` |
| `EditBehaviourGraph` | behaviour, graph | graph valid, compiles | `EditBehaviourGraph(old)` |
| `SetVariable` | scope, name, value/default | variable updated | `SetVariable(old)` |
| `ImportAsset` | file, kind | asset in project + licence record | `RemoveAsset` |
| `RemoveAsset` | asset id (confirm if used) | asset gone, usages warned | `ImportAsset(snapshot)` |
| `SetAnimation` | entity/prefab, state machine | animation valid | `SetAnimation(old)` |
| `EditUiScreen` | screen, widget tree | widgets valid, bindings resolve | `EditUiScreen(old)` |
| `SetInputBinding` | action, binding | binding updated, conflicts warned | `SetInputBinding(old)` |
| `SetProjectSettings` | fields | settings updated | `SetProjectSettings(old)` |
| `ApplyTemplate` | template id, options | project created from template | `(new project; n/a)` |
| `AgentTransaction` | label, command[] | all-or-nothing applied | `Undo whole transaction` |

Every command also: validates `requires` before apply (typed error,
no state change on failure), carries fa/en history label, emits change
events per affected Id, and is property-tested for inverse correctness
(docs/09). Agent mutations are `AgentTransaction` wrappers over these.

## Behaviour card catalogue (when / then)

| Card | Trigger | Parameters |
|------|---------|------------|
| `OnStart` | game/scene starts | — |
| `OnUpdate` | every tick | — |
| `OnKeyPressed` | action pressed | action |
| `OnKeyHeld` | action held | action |
| `OnTouch` | entity tapped | — |
| `OnCollide` | hits solid/tag | tag |
| `OnTriggerEnter` | enters zone/tag | tag |
| `OnTriggerExit` | leaves zone/tag | tag |
| `OnTimer` | every N seconds | seconds |
| `OnVariableChanged` | variable changes | variable |
| `OnHealthZero` | health reaches 0 | — |
| `OnCollect` | collectible taken | — |
| `MoveWithKeys` | — | speed |
| `Jump` | — | power |
| `Dash` | — | distance/cooldown |
| `Shoot` | — | prefab/speed/rate |
| `Spawn` | — | prefab/position |
| `DestroySelf` | — | effect? |
| `PlaySound` | — | clip/volume |
| `PlayMusic` | — | clip/crossfade |
| `SetVariable` | — | variable/value-or-expr |
| `AddToVariable` | — | variable/amount |
| `ChangeScene` | — | scene/transition |
| `ShowDialogue` | — | dialogue id |
| `GiveItem` | — | item/count |
| `CompleteQuest` | — | quest id |
| `CameraShake` | — | strength/duration |
| `TweenTo` | — | target/time/easing |
| `Wait` | — | seconds |
| `Repeat` | — | count/forever |
| `IfSentence` | condition sentence | then/else cards |
| `Patrol` | — | points/speed |
| `ChasePlayer` | — | range/speed |
| `FleePlayer` | — | range/speed |
| `SaveGame` | — | slot |
| `LoadGame` | — | slot |

Cards read as sentences in fa/en («وقتی سکه رو گرفتی، امتیاز رو یکی
زیاد کن»). Sentence-builder conditions: comparisons, variable checks,
distance, timer, random chance, has-item, quest-state. Actions compile to
the deterministic instruction list (docs/04); user code is the escape hatch
(stage 19), never a requirement.

## Component catalogue

| Component | Fields | Notes |
|-----------|--------|-------|
| `Transform` | x,y,rotation,scale,flip | always present |
| `Sprite` | asset,frame,tint,opacity,layer,order | visual |
| `AnimationPlayer` | stateMachine,state,speed | docs/03, stage 13 |
| `Body` | kind,shape,size,offset,layer,mask | collision, docs/05 |
| `PlatformerMotor` | speed,jump,coyote,buffer,fall | feel numbers stage 05 |
| `TopDownMotor` | speed,accel,friction | stage 20 |
| `Health` | max,current,i-frames,onDeath | damage system |
| `Damage` | amount,knockback,team | damage system |
| `Collectible` | variable,amount,respawn | coins/stars |
| `Spawner` | prefab,interval,maxAlive,area | waves/pickups |
| `CameraTarget` | weight,lookahead | stage 15 |
| `Parallax` | factorX,factorY | backgrounds |
| `SoundEmitter` | clip,volume,loop,spatial | stage 16 |
| `ParticleEmitter` | preset,rate,life,spread | stage 26 |
| `Behaviour` | behaviourId | cards/sentences/code |
| `Tag` | tags[] | queries «همهٔ دشمن‌ها» |
| `Interactable` | prompt,range,action | NPC/doors stage 27 |
| `Checkpoint` | order,respawnPoint | stage 28 |

## In-tool agent tool catalogue

| Tool | Class | Notes |
|------|-------|-------|
| `read_project_summary` | read | compact IR summary |
| `query_entities` | read | by tag/scene/name |
| `screenshot` | read | editor or playtest frame |
| `read_log` | read | runtime/agent log |
| `run_playtest` | read | scripted inputs + assertions |
| `create_entity` | mutate | via CreateEntity |
| `modify_entity` | mutate | transform/components |
| `delete_entity` | confirm | preview required |
| `paint_tiles` | mutate | region paint + autotile |
| `attach_behaviour` | mutate | cards/sentences |
| `edit_code` | confirm | diff preview required |
| `set_variable` | mutate | typed value |
| `search_library` | read | CC0 assets fa/en |
| `import_library_asset` | mutate | licence auto-recorded |
| `create_scene` | mutate | from blank/template |
| `delete_scene` | confirm | preview required |
| `export_game` | confirm | target + size report |
| `ask_user` | read | one clarifying question |

Classes: read = always allowed; mutate = allowed, visible, undoable;
confirm = explicit user confirmation with preview (docs/07). No shell, no
filesystem-outside-project, no network tools exist.

## Keyboard shortcuts

| Keys | Action |
|------|--------|
| `Ctrl+Z / Ctrl+Y` | undo / redo |
| `Ctrl+S` | save |
| `F5 or ▶` | play / stop |
| `Ctrl+E` | export dialog |
| `Delete` | delete selected (confirm if broad) |
| `Arrows / Shift+Arrows` | nudge 1px / 10px |
| `Ctrl+D` | duplicate selected |
| `G` | toggle grid snap |
| `B / E / I` | brush / eraser / eyedropper (tile mode) |
| `Space+drag / wheel` | pan / zoom canvas |
| `F9` | performance overlay |
| `Ctrl+K` | agent chat focus |
| `Esc` | close topmost / stop agent |
| `1..5` | rail sections |
| `?` | context help |

## Genre template specification (each is a complete game)

| Template | Core loop | Systems proven | Playtest assertion |
|----------|-----------|----------------|--------------------|
| Platformer | run/jump/collect/goal | motor, tiles, enemy, HUD, checkpoints | finish L1, coins>=5 |
| Top-down | explore/key/door/treasure | top-down motor, rooms, Y-sort | quest complete |
| Runner | dodge/collect/survive | procedural chunks, pooling, score | 60s run, restart clean |
| Puzzle | push/switch/solve | grid logic, undo-move, levels | solve L1-L3 |
| Shooter | aim/waves/boss | bullets, waves, pickups, juice | survive wave 1, boss phase |

## Naming and copy glossary (fa, locked)

| English | Persian |
|---------|---------|
| Scene | صحنه |
| Level | مرحله |
| Hero/Player | قهرمان |
| Enemy | دشمن |
| Behaviour | رفتار |
| Asset | دارایی |
| Play | اجرا کن |
| Export | خروجی بگیر |
| Save | ذخیره کن |
| Assistant (AI) | دستیار |
| Creator corner | ساختهٔ امین |
