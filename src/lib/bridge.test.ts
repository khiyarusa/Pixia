import { describe, expect, it } from 'vitest';
import {
  array,
  assert,
  boolean,
  constant,
  double,
  integer,
  jsonValue,
  option,
  property,
  record,
  string,
  type Arbitrary,
} from 'fast-check';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {
  BRIDGE_SCHEMA_VERSION,
  IR_SCHEMA_VERSION,
  isApplyResponseDto,
  isBehaviourTriggerDto,
  isCommandDto,
  isComponentDto,
  isProjectDto,
  isUiWidgetDto,
  type ApplyResponseDto,
  type ProjectDto,
  type SceneDto,
  type TransformDto,
} from './bridge';

function readFixture(path: string): unknown {
  return JSON.parse(readFileSync(join(process.cwd(), path), 'utf8')) as unknown;
}

const fixtureProject = readFixture('crates/pixia-ir/tests/fixtures/project.v1.json');
const fixtureApply = readFixture(
  'crates/pixia-commands/tests/fixtures/bridge.apply.response.json',
);

describe('Rust <-> TS typed bridge projection', () => {
  it('accepts the shared golden project fixture', () => {
    expect(isProjectDto(fixtureProject)).toBe(true);
    const project = fixtureProject as ProjectDto;
    expect(project.schemaVersion).toBe(IR_SCHEMA_VERSION);
    expect(project.scenes).toHaveLength(1);
    expect(project.scenes[0]?.entities).toHaveLength(2);
    expect(project.assets[0]?.licence).toBe('CC0-1.0');
  });

  it('accepts the shared Rust apply response fixture', () => {
    expect(isApplyResponseDto(fixtureApply)).toBe(true);
    const response = fixtureApply as ApplyResponseDto;
    expect(response.transaction.commands.map((c) => c.type)).toEqual([
      'moveEntity',
      'setComponentField',
    ]);
    expect(response.transaction.inverses.map((c) => c.type)).toEqual([
      'moveEntity',
      'setComponentField',
    ]);
    expect(response.transaction.events).toHaveLength(2);
    expect(response.undoDepth).toBe(1);
    expect(response.redoDepth).toBe(0);
    expect(response.transaction.commands.every(isCommandDto)).toBe(true);
  });

  it('bridge constants stay versioned with Rust', () => {
    expect(BRIDGE_SCHEMA_VERSION).toBe(1);
    expect(IR_SCHEMA_VERSION).toBe((fixtureProject as ProjectDto).schemaVersion);
  });

  it('fast-check: random ProjectDto projections validate and round-trip as JSON', () => {
    const finite = double({ min: -1000, max: 1000, noNaN: true, noDefaultInfinity: true });
    const id = integer({ min: 1, max: 100000 });
    const transform: Arbitrary<TransformDto> = record({
      type: constant('transform' as const),
      x: finite,
      y: finite,
      rotation: finite,
      scaleX: finite,
      scaleY: finite,
      flipX: boolean(),
      flipY: boolean(),
    });
    const scene: Arbitrary<SceneDto> = record({
      id,
      name: string({ minLength: 1, maxLength: 12 }),
      size: record({
        width: integer({ min: 1, max: 4096 }),
        height: integer({ min: 1, max: 4096 }),
      }),
      background: option(string({ maxLength: 8 }), { nil: null }),
      entities: array(
        record({
          id,
          name: string({ minLength: 1, maxLength: 10 }),
          components: array(transform, { minLength: 1, maxLength: 3 }),
        }),
        { maxLength: 3 },
      ),
      layers: constant([]),
    });
    const project: Arbitrary<ProjectDto> = record({
      schemaVersion: constant(IR_SCHEMA_VERSION),
      pixiaVersion: constant('0.1.0'),
      name: string({ minLength: 1, maxLength: 12 }),
      nextId: integer({ min: 1, max: 200000 }),
      scenes: array(scene, { maxLength: 3 }),
      assets: constant([]),
      variables: constant([]),
      behaviours: constant([]),
    });

    assert(
      property(project, (dto) => {
        expect(isProjectDto(dto)).toBe(true);
        const encoded = JSON.stringify(dto);
        const roundTripped: unknown = JSON.parse(encoded);
        expect(isProjectDto(roundTripped)).toBe(true);
        expect(JSON.stringify(roundTripped)).toBe(encoded);
        const broken: unknown = { ...dto, scenes: [{ ...dto.scenes[0], id: 'nope' }] };
        expect(isProjectDto(broken)).toBe(false);
        return true;
      }),
      { numRuns: 200 },
    );
  });

  it('accepts stage 22 grid puzzle bridge shapes', () => {
    expect(isComponentDto({ type: 'gridMotor', parMoves: 12 })).toBe(true);
    expect(isComponentDto({ type: 'gridMotor', parMoves: '12' })).toBe(false);
    expect(isBehaviourTriggerDto({ type: 'onBlockOnTarget' })).toBe(true);
    const base = {
      id: 42,
      name: 'undo',
      kind: 'button',
      x: 0,
      y: 0,
      width: 100,
      height: 40,
      anchor: 'topLeft',
      text: 'واگرد',
      textEn: 'Undo',
      style: 'secondary',
      fontSize: 16,
      visible: true,
    };
    expect(isUiWidgetDto({ ...base, action: { type: 'undo' } })).toBe(true);
    expect(isUiWidgetDto({ ...base, action: { type: 'nextLevel' } })).toBe(true);
    expect(isUiWidgetDto({ ...base, action: { type: 'startScene', scene: 7 } })).toBe(true);
    expect(isUiWidgetDto({ ...base, action: { type: 'startScene', scene: '7' } })).toBe(false);
  });

  it('fast-check: arbitrary JSON never makes the guards throw', () => {
    assert(
      property(jsonValue(), (value) => {
        isProjectDto(value);
        isCommandDto(value);
        isApplyResponseDto(value);
        return true;
      }),
      { numRuns: 100 },
    );
  });
});
