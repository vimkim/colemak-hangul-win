#!/usr/bin/env node
import { execFileSync, spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import zlib from 'node:zlib';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '..');
const WIDTH = 960;
const HEIGHT = 510;

const DEMO_TOKENS = [
  'KeyG', 'KeyK', 'KeyS', 'KeyR', 'KeyM', 'KeyF',
  'Space',
  'BracketLeft',
  'AltRight',
  'KeyS', 'KeyI', 'KeyD', 'KeyF',
  'BracketRight',
  'Digit1',
];
const EXPECTED_FINAL_OUTPUT = '한글 {rust}!';

// KS X 5002 Dubeolsik mapping for physical ANSI letter keys.
const DUBEOLSIK = {
  KeyQ: 'ㅂ', KeyW: 'ㅈ', KeyE: 'ㄷ', KeyR: 'ㄱ', KeyT: 'ㅅ',
  KeyY: 'ㅛ', KeyU: 'ㅕ', KeyI: 'ㅑ', KeyO: 'ㅐ', KeyP: 'ㅔ',
  KeyA: 'ㅁ', KeyS: 'ㄴ', KeyD: 'ㅇ', KeyF: 'ㄹ', KeyG: 'ㅎ',
  KeyH: 'ㅗ', KeyJ: 'ㅓ', KeyK: 'ㅏ', KeyL: 'ㅣ',
  KeyZ: 'ㅋ', KeyX: 'ㅌ', KeyC: 'ㅊ', KeyV: 'ㅍ', KeyB: 'ㅠ',
  KeyN: 'ㅜ', KeyM: 'ㅡ',
};

const KEYBOARD_ROWS = [
  [
    { code: 'Backquote', w: 1 },
    { code: 'Digit1', w: 1 }, { code: 'Digit2', w: 1 }, { code: 'Digit3', w: 1 },
    { code: 'Digit4', w: 1 }, { code: 'Digit5', w: 1 }, { code: 'Digit6', w: 1 },
    { code: 'Digit7', w: 1 }, { code: 'Digit8', w: 1 }, { code: 'Digit9', w: 1 },
    { code: 'Digit0', w: 1 }, { code: 'Minus', w: 1 }, { code: 'Equal', w: 1 },
    { code: 'Backspace', w: 2, label: 'Backspace', special: true },
  ],
  [
    { code: 'Tab', w: 1.5, label: 'Tab', special: true },
    { code: 'KeyQ', w: 1 }, { code: 'KeyW', w: 1 }, { code: 'KeyE', w: 1 },
    { code: 'KeyR', w: 1 }, { code: 'KeyT', w: 1 }, { code: 'KeyY', w: 1 },
    { code: 'KeyU', w: 1 }, { code: 'KeyI', w: 1 }, { code: 'KeyO', w: 1 },
    { code: 'KeyP', w: 1 }, { code: 'BracketLeft', w: 1 }, { code: 'BracketRight', w: 1 },
    { code: 'Backslash', w: 1.5 },
  ],
  [
    { code: 'CapsLock', w: 1.75, label: 'Caps', special: true },
    { code: 'KeyA', w: 1 }, { code: 'KeyS', w: 1 }, { code: 'KeyD', w: 1 },
    { code: 'KeyF', w: 1 }, { code: 'KeyG', w: 1 }, { code: 'KeyH', w: 1 },
    { code: 'KeyJ', w: 1 }, { code: 'KeyK', w: 1 }, { code: 'KeyL', w: 1 },
    { code: 'Semicolon', w: 1 }, { code: 'Quote', w: 1 },
    { code: 'Enter', w: 2.25, label: 'Enter', special: true },
  ],
  [
    { code: 'ShiftLeft', w: 2.25, label: 'Shift', special: true },
    { code: 'KeyZ', w: 1 }, { code: 'KeyX', w: 1 }, { code: 'KeyC', w: 1 },
    { code: 'KeyV', w: 1 }, { code: 'KeyB', w: 1 }, { code: 'KeyN', w: 1 },
    { code: 'KeyM', w: 1 }, { code: 'Comma', w: 1 }, { code: 'Period', w: 1 },
    { code: 'Slash', w: 1 },
    { code: 'ShiftRight', w: 2.75, label: 'Shift', special: true },
  ],
  [
    { code: 'ControlLeft', w: 1.25, label: 'Ctrl', special: true },
    { code: 'MetaLeft', w: 1.25, label: 'Win', special: true },
    { code: 'AltLeft', w: 1.25, label: 'Alt', special: true },
    { code: 'Space', w: 6.25, label: '', space: true },
    { code: 'AltRight', w: 1.25, label: 'R-Alt', sub: '한/영', toggle: true },
    { code: 'MetaRight', w: 1.25, label: 'Fn', special: true },
    { code: 'ContextMenu', w: 1.25, label: 'Menu', special: true },
    { code: 'ControlRight', w: 1.25, label: 'Ctrl', special: true },
  ],
];

const THEMES = {
  light: {
    name: 'light',
    outer: '#f8fafc',
    outerBorder: '#e2e8f0',
    windowBg: '#ffffff',
    titlebarBg: '#f1f5f9',
    tabActiveBg: '#ffffff',
    border: '#cbd5e1',
    borderSubtle: '#e2e8f0',
    ink: '#0f172a',
    inkSecondary: '#334155',
    muted: '#64748b',
    accent: '#0f766e',
    accentHover: '#115e59',
    accentSoft: '#f0fdfa',
    accentBorder: '#5eead4',
    accentText: '#ffffff',
    taskbarBg: '#eef2f6',
    taskbarPill: '#ffffff',
    taskbarIcon: '#334155',
    deckBg: '#e2e8f0',
    deckBorder: '#cbd5e1',
    keyBg: '#ffffff',
    keySpecialBg: '#f1f5f9',
    keyBorder: '#cbd5e1',
    keyBevel: '#94a3b8',
    keyPhys: '#64748b',
    keyLegend: '#0f172a',
    winClose: '#64748b',
  },
  dark: {
    name: 'dark',
    outer: '#0d1117',
    outerBorder: '#30363d',
    windowBg: '#161b22',
    titlebarBg: '#0d1117',
    tabActiveBg: '#161b22',
    border: '#30363d',
    borderSubtle: '#21262d',
    ink: '#f0f6fc',
    inkSecondary: '#c9d1d9',
    muted: '#8b949e',
    accent: '#2dd4bf',
    accentHover: '#14b8a6',
    accentSoft: '#0f2926',
    accentBorder: '#115e59',
    accentText: '#042f2e',
    taskbarBg: '#0f141b',
    taskbarPill: '#21262d',
    taskbarIcon: '#c9d1d9',
    deckBg: '#0d1117',
    deckBorder: '#30363d',
    keyBg: '#21262d',
    keySpecialBg: '#161b22',
    keyBorder: '#30363d',
    keyBevel: '#090c10',
    keyPhys: '#8b949e',
    keyLegend: '#f0f6fc',
    winClose: '#8b949e',
  },
};

function parseArgs(argv) {
  const opts = { previewDir: null, verifyGifDir: null };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--preview-dir' && argv[i + 1]) {
      opts.previewDir = path.resolve(argv[++i]);
    } else if (argv[i] === '--verify-gif' && argv[i + 1]) {
      opts.verifyGifDir = path.resolve(argv[++i]);
    } else if (argv[i] === '--help' || argv[i] === '-h') {
      console.log('Usage: node scripts/generate-demo-gif.mjs [--preview-dir <dir>] [--verify-gif <dir>]');
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${argv[i]}`);
    }
  }
  return opts;
}

function loadSpec() {
  const specPath = path.join(REPO_ROOT, 'spec', 'colemakp.json');
  const raw = JSON.parse(fs.readFileSync(specPath, 'utf8'));
  const byCode = new Map();
  for (const key of raw.keys) {
    byCode.set(key.code, key);
  }
  return { spec: raw, byCode };
}

function runSimulation() {
  const args = [
    'run', '-q', '-p', 'colemak-hangul-win-cli', '--',
    'simulate', '--profile', 'colemakp', '--mode', 'ko',
    ...DEMO_TOKENS,
  ];
  const stdout = execFileSync('cargo', args, {
    cwd: REPO_ROOT,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  const lines = stdout.split(/\r?\n/).map((l) => l.trimEnd()).filter(Boolean);
  const steps = [];
  let finalOutput = null;

  for (const line of lines) {
    if (line.startsWith('Final output: ')) {
      finalOutput = line.slice('Final output: '.length);
      continue;
    }
    const m = line.match(/^(\S+)\s+mode=(Hangul|English)\s+committed=("(?:\\.|[^"\\])*")\s+composing=(None|Some\('(.+?)'\))$/);
    if (!m) {
      throw new Error(`Unexpected simulate output line: ${line}`);
    }
    steps.push({
      token: m[1],
      mode: m[2],
      committed: JSON.parse(m[3]),
      composing: m[4] === 'None' ? null : m[5],
    });
  }

  if (finalOutput !== EXPECTED_FINAL_OUTPUT) {
    throw new Error(`Simulation final output mismatch: got ${JSON.stringify(finalOutput)}, expected ${JSON.stringify(EXPECTED_FINAL_OUTPUT)}`);
  }
  if (steps.length !== DEMO_TOKENS.length) {
    throw new Error(`Expected ${DEMO_TOKENS.length} simulation steps, got ${steps.length}`);
  }
  return steps;
}

function physLabel(code, byCode) {
  const k = byCode.get(code);
  if (!k) return code;
  const ch = k.qwerty.base;
  return /^[a-z]$/.test(ch) ? ch.toUpperCase() : ch;
}

function buildTimeline(steps, byCode) {
  const frames = [];
  let text = '';
  let composing = null;
  let mode = 'Hangul';
  let pulseToggle = false;

  const push = (tag, durationMs, opts = {}) => {
    frames.push({
      tag,
      durationMs,
      text,
      composing,
      mode,
      activeKey: opts.activeKey ?? null,
      telemetry: opts.telemetry ?? 'Colemakp Hangul · Dubeolsik',
      telemetryKind: opts.telemetryKind ?? 'idle',
      caretOn: opts.caretOn ?? true,
      pulseToggle: Boolean(opts.pulseToggle),
    });
  };

  // Opening idle frame
  push('start', 550, {
    telemetry: 'Colemakp Hangul · Dubeolsik',
    telemetryKind: 'idle',
  });

  for (let i = 0; i < steps.length; i++) {
    const step = steps[i];
    const prevMode = mode;
    const prevComposing = composing;
    const nextText = text + step.committed;
    text = nextText;
    composing = step.composing;
    mode = step.mode;

    let telemetry = '';
    let telemetryKind = 'key';
    let downMs = 175;
    let upMs = 105;

    if (step.token === 'AltRight') {
      const fromGlyph = prevMode === 'Hangul' ? '가' : 'A';
      const toGlyph = mode === 'Hangul' ? '가' : 'A';
      telemetry = `Right Alt  ${fromGlyph} → ${toGlyph}`;
      telemetryKind = 'toggle';
      downMs = 360;
      upMs = 460;
      pulseToggle = true;
    } else if (step.token === 'Space') {
      const committedView = text;
      telemetry = `Space → commit "${committedView}"`;
      telemetryKind = 'accent';
      downMs = 230;
      upMs = 200;
      pulseToggle = false;
    } else {
      const pLabel = physLabel(step.token, byCode);
      const specKey = byCode.get(step.token);
      const isSwap = specKey && specKey.origin === 'colemakp_swap';
      if (mode === 'Hangul' && DUBEOLSIK[step.token]) {
        const jamo = DUBEOLSIK[step.token];
        const compNote = composing ? (prevComposing ? ` · ${prevComposing} → ${composing}` : ` · ${composing}`) : '';
        telemetry = `Phys ${pLabel} → ${jamo}${compNote}`;
        telemetryKind = 'key';
      } else if (isSwap) {
        telemetry = `Phys ${pLabel} → ${step.committed}  (colemakp)`;
        telemetryKind = 'accent';
        downMs = 280;
        upMs = step.token === 'BracketLeft' ? 240 : 180;
      } else if (mode === 'English') {
        const isRemap = specKey && specKey.origin === 'colemak_remap';
        telemetry = `Phys ${pLabel} → ${step.committed}${isRemap ? '  (colemak)' : ''}`;
        telemetryKind = 'key';
      } else {
        telemetry = `Phys ${pLabel} → ${step.committed}`;
        telemetryKind = 'key';
      }
      pulseToggle = false;
    }

    const downTag = i === 2 ? 'composing' : (step.token === 'AltRight' ? 'toggle' : null);
    push(downTag, downMs, {
      activeKey: step.token,
      telemetry,
      telemetryKind,
      caretOn: true,
      pulseToggle,
    });

    if (i < steps.length - 1) {
      push(null, upMs, {
        activeKey: null,
        telemetry: step.token === 'AltRight'
          ? 'Colemakp Hangul · English (Colemakp)'
          : telemetry,
        telemetryKind: step.token === 'AltRight' ? 'toggle-hold' : 'idle',
        caretOn: true,
        pulseToggle: step.token === 'AltRight',
      });
    }
  }

  // Final blinking caret hold
  const finalTelemetry = `${EXPECTED_FINAL_OUTPUT} · Right Alt: A <-> 가`;
  push('final', 600, { telemetry: finalTelemetry, telemetryKind: 'done', caretOn: true });
  push(null, 520, { telemetry: finalTelemetry, telemetryKind: 'done', caretOn: false });
  push(null, 600, { telemetry: finalTelemetry, telemetryKind: 'done', caretOn: true });
  push(null, 520, { telemetry: finalTelemetry, telemetryKind: 'done', caretOn: false });

  return frames;
}

function escapeHtml(s) {
  return String(s)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;');
}

function buildKeycapModel(byCode) {
  return KEYBOARD_ROWS.map((row) =>
    row.map((cell) => {
      const spec = byCode.get(cell.code);
      if (!spec) {
        return {
          code: cell.code,
          w: cell.w,
          special: Boolean(cell.special),
          space: Boolean(cell.space),
          toggle: Boolean(cell.toggle),
          label: cell.label ?? '',
          sub: cell.sub ?? '',
        };
      }
      const qBase = spec.qwerty.base;
      const phys = /^[a-z]$/.test(qBase) ? qBase.toUpperCase() : qBase;
      const isSwap = spec.origin === 'colemakp_swap';
      const isRemap = spec.origin === 'colemak_remap';
      const enBase = spec.colemakp.base;
      const enLegend = /^[a-z]$/.test(enBase) ? enBase.toUpperCase() : enBase;
      // Non-jamo, non-swap punctuation (e.g. Semicolon) outputs QWERTY in Hangul mode.
      const koLegend = DUBEOLSIK[cell.code] ?? (isSwap ? enLegend : phys);
      return {
        code: cell.code,
        w: cell.w,
        special: false,
        space: false,
        toggle: false,
        phys,
        enLegend,
        koLegend,
        isSwap,
        isRemap,
      };
    })
  );
}

function buildSceneHtml(theme, keyRows) {
  const keysJson = JSON.stringify(keyRows);
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<style>
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body {
    width: ${WIDTH}px;
    height: ${HEIGHT}px;
    overflow: hidden;
    background: ${theme.outer};
    font-family: "Segoe UI Variable Text", "Segoe UI", "Malgun Gothic", sans-serif;
    color: ${theme.ink};
    -webkit-font-smoothing: antialiased;
  }
  .canvas {
    width: ${WIDTH}px;
    height: ${HEIGHT}px;
    padding: 16px 20px 16px;
    background: ${theme.outer};
    border: 1px solid ${theme.outerBorder};
    border-radius: 12px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  /* Windows 11 Editor + Taskbar Frame */
  .desktop-frame {
    border: 1px solid ${theme.border};
    border-radius: 10px;
    overflow: hidden;
    background: ${theme.windowBg};
    display: flex;
    flex-direction: column;
    height: 224px;
  }
  .titlebar {
    height: 36px;
    background: ${theme.titlebarBg};
    border-bottom: 1px solid ${theme.borderSubtle};
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    padding-left: 10px;
  }
  .tab-strip {
    display: flex;
    align-items: flex-end;
    gap: 6px;
    height: 100%;
  }
  .tab {
    height: 29px;
    background: ${theme.tabActiveBg};
    border: 1px solid ${theme.borderSubtle};
    border-bottom: none;
    border-radius: 7px 7px 0 0;
    padding: 0 12px;
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12.5px;
    font-weight: 600;
    color: ${theme.ink};
    margin-bottom: -1px;
  }
  .tab-dot {
    width: 7px;
    height: 7px;
    border-radius: 99px;
    background: ${theme.accent};
  }
  .tab-sub {
    font-weight: 400;
    color: ${theme.muted};
    font-size: 11.5px;
  }
  .win-controls {
    display: flex;
    height: 36px;
    align-items: center;
  }
  .win-btn {
    width: 38px;
    height: 36px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: ${theme.winClose};
  }
  .editor-toolbar {
    height: 34px;
    padding: 0 16px;
    border-bottom: 1px solid ${theme.borderSubtle};
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: ${theme.windowBg};
  }
  .toolbar-left {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 11.5px;
    color: ${theme.muted};
    font-family: "Cascadia Mono", Consolas, "Malgun Gothic", monospace;
  }
  .mode-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 8px;
    border-radius: 5px;
    border: 1px solid ${theme.accentBorder};
    background: ${theme.accentSoft};
    color: ${theme.accent};
    font-weight: 700;
    font-size: 11.5px;
    min-width: 76px;
    justify-content: center;
  }
  .mode-chip.en {
    border-color: ${theme.border};
    background: ${theme.titlebarBg};
    color: ${theme.inkSecondary};
  }
  .telemetry {
    font-family: "Cascadia Mono", Consolas, "Malgun Gothic", monospace;
    font-size: 12px;
    font-weight: 600;
    padding: 3px 10px;
    border-radius: 5px;
    border: 1px solid ${theme.borderSubtle};
    background: ${theme.titlebarBg};
    color: ${theme.inkSecondary};
    letter-spacing: -0.1px;
  }
  .telemetry.accent, .telemetry.toggle, .telemetry.toggle-hold, .telemetry.done {
    border-color: ${theme.accentBorder};
    background: ${theme.accentSoft};
    color: ${theme.accent};
  }
  .editor-body {
    flex: 1;
    display: flex;
    align-items: center;
    padding: 0 20px 0 0;
    background: ${theme.windowBg};
    position: relative;
  }
  .gutter {
    width: 48px;
    text-align: right;
    padding-right: 16px;
    color: ${theme.muted};
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 15px;
    user-select: none;
    opacity: 0.65;
  }
  .editor-line {
    font-family: "Cascadia Mono", Consolas, "Malgun Gothic", monospace;
    font-size: 32px;
    font-weight: 500;
    line-height: 1.3;
    letter-spacing: 0.2px;
    color: ${theme.ink};
    display: flex;
    align-items: center;
    white-space: pre;
    min-height: 46px;
  }
  .composing {
    background: ${theme.accentSoft};
    border-bottom: 3px dotted ${theme.accent};
    color: ${theme.ink};
    padding: 0 2px;
    margin-right: 2px;
    border-radius: 3px 3px 0 0;
  }
  .caret {
    display: inline-block;
    width: 2.5px;
    height: 36px;
    background: ${theme.accent};
    margin-left: 1px;
    border-radius: 1px;
  }
  .caret.off {
    opacity: 0;
  }
  .hint-badge {
    position: absolute;
    right: 18px;
    bottom: 12px;
    font-family: "Cascadia Mono", Consolas, "Malgun Gothic", monospace;
    font-size: 11px;
    color: ${theme.muted};
    opacity: 0.9;
  }
  /* Windows 11 Taskbar */
  .taskbar {
    height: 38px;
    background: ${theme.taskbarBg};
    border-top: 1px solid ${theme.border};
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 12px;
  }
  .taskbar-spacer {
    width: 170px;
  }
  .taskbar-center {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tb-icon-btn {
    width: 30px;
    height: 28px;
    border-radius: 5px;
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
  }
  .tb-icon-btn.active {
    background: ${theme.taskbarPill};
    border: 1px solid ${theme.borderSubtle};
  }
  .tb-icon-btn.active::after {
    content: "";
    position: absolute;
    bottom: 2px;
    left: 9px;
    right: 9px;
    height: 2.5px;
    border-radius: 2px;
    background: ${theme.accent};
  }
  .tray {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 10px;
    width: 210px;
  }
  .ime-pill {
    height: 26px;
    padding: 0 8px;
    border-radius: 5px;
    display: flex;
    align-items: center;
    gap: 6px;
    border: 1px solid ${theme.borderSubtle};
    background: ${theme.windowBg};
  }
  .ime-pill.pulse {
    border-color: ${theme.accent};
    background: ${theme.accentSoft};
  }
  .ime-glyph {
    font-size: 14px;
    font-weight: 800;
    color: ${theme.accent};
    width: 15px;
    text-align: center;
    line-height: 1;
  }
  .ime-pill.en .ime-glyph {
    color: ${theme.ink};
  }
  .ime-pill.pulse .ime-glyph {
    color: ${theme.accent};
  }
  .ime-meta {
    display: flex;
    flex-direction: column;
    line-height: 1.05;
    font-size: 9px;
    color: ${theme.muted};
    font-weight: 600;
  }
  .tray-clock {
    font-size: 10.5px;
    line-height: 1.1;
    color: ${theme.inkSecondary};
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  /* Tactile ANSI 60% Keyboard Deck */
  .deck {
    flex: 1;
    background: ${theme.deckBg};
    border: 1px solid ${theme.deckBorder};
    border-radius: 10px;
    padding: 10px 12px 12px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .kb-row {
    flex: 1;
    display: flex;
    gap: 5px;
  }
  .key {
    position: relative;
    border-radius: 6px;
    background: ${theme.keyBg};
    border: 1px solid ${theme.keyBorder};
    box-shadow: 0 3px 0 ${theme.keyBevel};
    display: flex;
    align-items: center;
    justify-content: center;
    color: ${theme.keyLegend};
    overflow: hidden;
    transform: translateY(0);
  }
  .key.special {
    background: ${theme.keySpecialBg};
    color: ${theme.muted};
    font-size: 11px;
    font-weight: 600;
  }
  .key.toggle {
    background: ${theme.accentSoft};
    border: 1.5px solid ${theme.accent};
    color: ${theme.accent};
    flex-direction: column;
    line-height: 1.1;
  }
  .key.toggle .t-main {
    font-size: 10.5px;
    font-weight: 700;
  }
  .key.toggle .t-sub {
    font-size: 10px;
    font-weight: 600;
    opacity: 0.9;
  }
  .key.pressed {
    background: ${theme.accent} !important;
    border-color: ${theme.accent} !important;
    box-shadow: 0 1px 0 ${theme.accentHover} !important;
    color: ${theme.accentText} !important;
    transform: translateY(2px);
  }
  .key.pressed .phys,
  .key.pressed .t-sub,
  .key.pressed .t-main,
  .key.pressed .legend,
  .key.pressed .space-label {
    color: ${theme.accentText} !important;
  }
  .key.pressed .swap-dot {
    background: ${theme.accentText} !important;
  }
  .phys {
    position: absolute;
    top: 3px;
    left: 5px;
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 9px;
    font-weight: 600;
    color: ${theme.keyPhys};
    line-height: 1;
    opacity: 0.85;
  }
  .legend {
    font-family: "Cascadia Mono", Consolas, "Malgun Gothic", monospace;
    font-size: 16px;
    font-weight: 700;
    margin-top: 6px;
    line-height: 1;
    color: ${theme.keyLegend};
  }
  .legend.jamo {
    font-size: 16px;
  }
  .swap-dot {
    position: absolute;
    top: 5px;
    right: 5px;
    width: 4.5px;
    height: 4.5px;
    border-radius: 99px;
    background: ${theme.accent};
  }
  .space-label {
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 10.5px;
    font-weight: 600;
    color: ${theme.muted};
    letter-spacing: 0.6px;
  }
</style>
</head>
<body>
  <div class="canvas">
    <div class="desktop-frame">
      <div class="titlebar">
        <div class="tab-strip">
          <div class="tab">
            <span class="tab-dot"></span>
            <span>notes.md</span>
            <span class="tab-sub">— Colemakp Hangul</span>
          </div>
        </div>
        <div class="win-controls">
          <div class="win-btn">
            <svg width="10" height="10" viewBox="0 0 10 10"><path d="M1 5h8" stroke="currentColor" stroke-width="1.2"/></svg>
          </div>
          <div class="win-btn">
            <svg width="10" height="10" viewBox="0 0 10 10"><rect x="1.5" y="1.5" width="7" height="7" fill="none" stroke="currentColor" stroke-width="1.2"/></svg>
          </div>
          <div class="win-btn">
            <svg width="10" height="10" viewBox="0 0 10 10"><path d="M1.5 1.5l7 7M8.5 1.5l-7 7" stroke="currentColor" stroke-width="1.2"/></svg>
          </div>
        </div>
      </div>

      <div class="editor-toolbar">
        <div class="toolbar-left">
          <span id="modeChip" class="mode-chip">가 한글</span>
          <span>spec v1.0.0 · ANSI-104</span>
        </div>
        <div id="telemetry" class="telemetry">Colemakp Hangul · Dubeolsik</div>
      </div>

      <div class="editor-body">
        <div class="gutter">1</div>
        <div class="editor-line"><span id="committed"></span><span id="composing" class="composing" style="display:none"></span><span id="caret" class="caret"></span></div>
        <div id="hintBadge" class="hint-badge">dot = colemakp shift-swap (active in Hangul &amp; English)</div>
      </div>

      <div class="taskbar">
        <div class="taskbar-spacer"></div>
        <div class="taskbar-center">
          <div class="tb-icon-btn" aria-label="Start">
            <svg width="16" height="16" viewBox="0 0 16 16">
              <rect x="1" y="1" width="6.2" height="6.2" rx="0.8" fill="#0ea5e9"/>
              <rect x="8.8" y="1" width="6.2" height="6.2" rx="0.8" fill="#0ea5e9"/>
              <rect x="1" y="8.8" width="6.2" height="6.2" rx="0.8" fill="#0284c7"/>
              <rect x="8.8" y="8.8" width="6.2" height="6.2" rx="0.8" fill="#0284c7"/>
            </svg>
          </div>
          <div class="tb-icon-btn active" aria-label="Editor">
            <svg width="15" height="15" viewBox="0 0 16 16">
              <rect x="2" y="1.5" width="12" height="13" rx="2" fill="none" stroke="${theme.accent}" stroke-width="1.5"/>
              <path d="M5 5.5h6M5 8.5h6M5 11.5h3.5" stroke="${theme.accent}" stroke-width="1.4" stroke-linecap="round"/>
            </svg>
          </div>
        </div>
        <div class="tray">
          <svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="${theme.taskbarIcon}" stroke-width="1.4" stroke-linecap="round">
            <path d="M2 6a9 9 0 0 1 12 0"/>
            <path d="M4.6 8.8a5.5 5.5 0 0 1 6.8 0"/>
            <circle cx="8" cy="12" r="1" fill="${theme.taskbarIcon}" stroke="none"/>
          </svg>
          <svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="${theme.taskbarIcon}" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">
            <path d="M2.5 6.2h2.8L8.8 3.2v9.6l-3.5-3H2.5z"/>
            <path d="M11.2 5.7a3.2 3.2 0 0 1 0 4.6"/>
          </svg>
          <div id="imePill" class="ime-pill">
            <span id="imeGlyph" class="ime-glyph">가</span>
            <span class="ime-meta"><span>KOR</span><span>Colemakp</span></span>
          </div>
          <div class="tray-clock">19:59</div>
        </div>
      </div>
    </div>

    <div id="deck" class="deck"></div>
  </div>

<script>
(() => {
  const KEY_ROWS = ${keysJson};
  const keyEls = new Map();
  const legendEls = new Map();

  const deck = document.getElementById('deck');
  for (const row of KEY_ROWS) {
    const rowEl = document.createElement('div');
    rowEl.className = 'kb-row';
    for (const k of row) {
      const el = document.createElement('div');
      el.className = 'key' + (k.special ? ' special' : '') + (k.toggle ? ' toggle' : '');
      el.style.flex = String(k.w);
      if (k.toggle) {
        const m = document.createElement('span');
        m.className = 't-main';
        m.textContent = k.label;
        const s = document.createElement('span');
        s.className = 't-sub';
        s.textContent = k.sub;
        el.appendChild(m);
        el.appendChild(s);
      } else if (k.space) {
        const sl = document.createElement('span');
        sl.className = 'space-label';
        sl.textContent = 'Colemakp · KS X 5002';
        el.appendChild(sl);
      } else if (k.special) {
        el.textContent = k.label;
      } else {
        const ph = document.createElement('span');
        ph.className = 'phys';
        ph.textContent = k.phys;
        el.appendChild(ph);
        if (k.isSwap) {
          const dot = document.createElement('span');
          dot.className = 'swap-dot';
          el.appendChild(dot);
        }
        const lg = document.createElement('span');
        lg.className = 'legend';
        lg.textContent = k.koLegend;
        el.appendChild(lg);
        legendEls.set(k.code, { el: lg, k });
      }
      keyEls.set(k.code, el);
      rowEl.appendChild(el);
    }
    deck.appendChild(rowEl);
  }

  let currentActive = null;

  window.__setFrame = function(f) {
    document.getElementById('committed').textContent = f.text;
    const compEl = document.getElementById('composing');
    if (f.composing) {
      compEl.textContent = f.composing;
      compEl.style.display = 'inline';
    } else {
      compEl.textContent = '';
      compEl.style.display = 'none';
    }
    const caretEl = document.getElementById('caret');
    caretEl.className = f.caretOn ? 'caret' : 'caret off';

    const telEl = document.getElementById('telemetry');
    telEl.textContent = f.telemetry;
    telEl.className = 'telemetry ' + f.telemetryKind;

    const isKo = f.mode === 'Hangul';
    const modeChip = document.getElementById('modeChip');
    modeChip.textContent = isKo ? '가 한글' : 'A English';
    modeChip.className = isKo ? 'mode-chip' : 'mode-chip en';

    const imePill = document.getElementById('imePill');
    const imeGlyph = document.getElementById('imeGlyph');
    imeGlyph.textContent = isKo ? '가' : 'A';
    imePill.className = 'ime-pill' + (isKo ? '' : ' en') + (f.pulseToggle ? ' pulse' : '');

    for (const entry of legendEls.values()) {
      const next = isKo ? entry.k.koLegend : entry.k.enLegend;
      if (entry.el.textContent !== next) {
        entry.el.textContent = next;
        entry.el.className = isKo && !entry.k.isSwap ? 'legend jamo' : 'legend';
      }
    }

    if (currentActive && keyEls.has(currentActive)) {
      keyEls.get(currentActive).classList.remove('pressed');
    }
    currentActive = f.activeKey;
    if (currentActive && keyEls.has(currentActive)) {
      keyEls.get(currentActive).classList.add('pressed');
    }
  };
})();
</script>
</body>
</html>`;
}

function findBrowser() {
  const candidates = [
    process.env.CHROME_PATH,
    'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
    'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe',
    'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe',
  ].filter(Boolean);
  for (const c of candidates) {
    if (fs.existsSync(c)) return c;
  }
  throw new Error('Could not find Chrome or Edge binary. Set CHROME_PATH.');
}

function launchBrowser(browserPath, userDataDir) {
  return new Promise((resolve, reject) => {
    const proc = spawn(
      browserPath,
      [
        '--headless=new',
        '--disable-gpu',
        '--no-sandbox',
        '--disable-dev-shm-usage',
        '--disable-extensions',
        '--no-first-run',
        '--no-default-browser-check',
        '--remote-debugging-port=0',
        `--user-data-dir=${userDataDir}`,
        `--window-size=${WIDTH},${HEIGHT}`,
        '--hide-scrollbars',
        '--force-device-scale-factor=1',
        'about:blank',
      ],
      { stdio: ['ignore', 'ignore', 'pipe'] }
    );

    let stderrBuf = '';
    const timer = setTimeout(() => {
      proc.kill();
      reject(new Error(`Timed out waiting for DevTools endpoint.\n${stderrBuf}`));
    }, 15000);

    proc.stderr.on('data', (chunk) => {
      stderrBuf += chunk.toString('utf8');
      const m = stderrBuf.match(/DevTools listening on (ws:\/\/[^\s]+)/);
      if (m) {
        clearTimeout(timer);
        resolve({ proc, wsUrl: m[1] });
      }
    });

    proc.once('exit', (code) => {
      clearTimeout(timer);
      reject(new Error(`Browser exited early (code=${code}).\n${stderrBuf}`));
    });
  });
}

class CdpClient {
  constructor(ws) {
    this.ws = ws;
    this.nextId = 1;
    this.pending = new Map();
    ws.addEventListener('message', (ev) => {
      const msg = JSON.parse(String(ev.data));
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) {
          reject(new Error(`CDP error: ${JSON.stringify(msg.error)}`));
        } else {
          resolve(msg.result ?? {});
        }
      }
    });
  }

  static async connect(browserWsUrl) {
    const u = new URL(browserWsUrl);
    const targetsRes = await fetch(`http://${u.host}/json/list`);
    const targets = await targetsRes.json();
    const pageTarget = targets.find((t) => t.type === 'page') ?? targets[0];
    if (!pageTarget?.webSocketDebuggerUrl) {
      throw new Error('No CDP page target found');
    }
    const ws = new WebSocket(pageTarget.webSocketDebuggerUrl);
    await new Promise((resolve, reject) => {
      ws.addEventListener('open', resolve, { once: true });
      ws.addEventListener('error', reject, { once: true });
    });
    return new CdpClient(ws);
  }

  send(method, params = {}) {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }

  close() {
    this.ws.close();
  }
}

// --- Pure Node.js PNG decoder (8-bit RGB/RGBA, non-interlaced, filters 0..4) ---
function paeth(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a);
  const pb = Math.abs(p - b);
  const pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  if (pb <= pc) return b;
  return c;
}

function decodePng(buf, bgRgb) {
  const sig = [137, 80, 78, 71, 13, 10, 26, 10];
  for (let i = 0; i < 8; i++) {
    if (buf[i] !== sig[i]) throw new Error('Invalid PNG signature');
  }
  let off = 8;
  let width = 0;
  let height = 0;
  let bitDepth = 0;
  let colorType = 0;
  const idatParts = [];
  while (off < buf.length) {
    const len = buf.readUInt32BE(off);
    const type = buf.toString('ascii', off + 4, off + 8);
    const data = buf.subarray(off + 8, off + 8 + len);
    off += 12 + len;
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      bitDepth = data[8];
      colorType = data[9];
      const interlace = data[12];
      if (bitDepth !== 8 || (colorType !== 2 && colorType !== 6) || interlace !== 0) {
        throw new Error(`Unsupported PNG format: depth=${bitDepth} color=${colorType} interlace=${interlace}`);
      }
    } else if (type === 'IDAT') {
      idatParts.push(data);
    } else if (type === 'IEND') {
      break;
    }
  }
  const bpp = colorType === 6 ? 4 : 3;
  const stride = width * bpp;
  const raw = zlib.inflateSync(Buffer.concat(idatParts));
  const recon = new Uint8Array(height * stride);
  const rgb = new Uint8Array(width * height * 3);

  for (let y = 0; y < height; y++) {
    const rowIn = y * (stride + 1);
    const filter = raw[rowIn];
    const rowOut = y * stride;
    const prevOut = (y - 1) * stride;
    for (let x = 0; x < stride; x++) {
      const val = raw[rowIn + 1 + x];
      const a = x >= bpp ? recon[rowOut + x - bpp] : 0;
      const b = y > 0 ? recon[prevOut + x] : 0;
      const c = y > 0 && x >= bpp ? recon[prevOut + x - bpp] : 0;
      let out = val;
      if (filter === 1) out = (val + a) & 0xff;
      else if (filter === 2) out = (val + b) & 0xff;
      else if (filter === 3) out = (val + ((a + b) >> 1)) & 0xff;
      else if (filter === 4) out = (val + paeth(a, b, c)) & 0xff;
      else if (filter !== 0) throw new Error(`Unknown PNG filter ${filter}`);
      recon[rowOut + x] = out;
    }
  }

  for (let i = 0, p = 0; i < width * height; i++) {
    const s = i * bpp;
    if (bpp === 4) {
      const alpha = recon[s + 3];
      if (alpha === 255) {
        rgb[p++] = recon[s];
        rgb[p++] = recon[s + 1];
        rgb[p++] = recon[s + 2];
      } else {
        const inv = 255 - alpha;
        rgb[p++] = (recon[s] * alpha + bgRgb[0] * inv + 127) / 255 | 0;
        rgb[p++] = (recon[s + 1] * alpha + bgRgb[1] * inv + 127) / 255 | 0;
        rgb[p++] = (recon[s + 2] * alpha + bgRgb[2] * inv + 127) / 255 | 0;
      }
    } else {
      rgb[p++] = recon[s];
      rgb[p++] = recon[s + 1];
      rgb[p++] = recon[s + 2];
    }
  }
  return { width, height, rgb };
}

function hexToRgb(hex) {
  const h = hex.replace('#', '');
  return [
    parseInt(h.slice(0, 2), 16),
    parseInt(h.slice(2, 4), 16),
    parseInt(h.slice(4, 6), 16),
  ];
}

// --- Median-cut 255-color palette builder (index 255 reserved for transparency) ---
function buildPalette(framesRgb, maxColors = 255) {
  const hist = new Map();
  for (const rgb of framesRgb) {
    for (let i = 0; i < rgb.length; i += 3) {
      const key = (rgb[i] << 16) | (rgb[i + 1] << 8) | rgb[i + 2];
      hist.set(key, (hist.get(key) ?? 0) + 1);
    }
  }

  let entries = [];
  for (const [key, count] of hist.entries()) {
    entries.push({
      r: (key >> 16) & 0xff,
      g: (key >> 8) & 0xff,
      b: key & 0xff,
      // Sublinear weight preserves tiny accent pixels and text anti-aliasing.
      w: Math.sqrt(count),
      raw: count,
    });
  }

  let palette;
  if (entries.length <= maxColors) {
    palette = entries.map((e) => [e.r, e.g, e.b]);
  } else {
    const boxes = [entries];
    while (boxes.length < maxColors) {
      let bestIdx = -1;
      let bestScore = -1;
      let bestChannel = 'r';

      for (let i = 0; i < boxes.length; i++) {
        const box = boxes[i];
        if (box.length < 2) continue;
        let rMin = 255, rMax = 0, gMin = 255, gMax = 0, bMin = 255, bMax = 0;
        let wSum = 0;
        for (const e of box) {
          if (e.r < rMin) rMin = e.r;
          if (e.r > rMax) rMax = e.r;
          if (e.g < gMin) gMin = e.g;
          if (e.g > gMax) gMax = e.g;
          if (e.b < bMin) bMin = e.b;
          if (e.b > bMax) bMax = e.b;
          wSum += e.w;
        }
        const rr = rMax - rMin;
        const gr = gMax - gMin;
        const br = bMax - bMin;
        const range = Math.max(rr, gr, br);
        const score = range * Math.sqrt(wSum);
        if (score > bestScore) {
          bestScore = score;
          bestIdx = i;
          bestChannel = rr >= gr && rr >= br ? 'r' : (gr >= br ? 'g' : 'b');
        }
      }

      if (bestIdx === -1) break;
      const box = boxes[bestIdx];
      box.sort((a, b) => a[bestChannel] - b[bestChannel]);
      let totalW = 0;
      for (const e of box) totalW += e.w;
      let acc = 0;
      let split = 1;
      for (let i = 0; i < box.length - 1; i++) {
        acc += box[i].w;
        if (acc >= totalW * 0.5) {
          split = i + 1;
          break;
        }
      }
      boxes.splice(bestIdx, 1, box.slice(0, split), box.slice(split));
    }

    palette = boxes.map((box) => {
      let rw = 0, gw = 0, bw = 0, tw = 0;
      for (const e of box) {
        rw += e.r * e.raw;
        gw += e.g * e.raw;
        bw += e.b * e.raw;
        tw += e.raw;
      }
      return [Math.round(rw / tw), Math.round(gw / tw), Math.round(bw / tw)];
    });
  }

  while (palette.length < 256) {
    palette.push([0, 0, 0]);
  }
  return palette;
}

function quantizeFrame(rgb, palette, cache) {
  const count = rgb.length / 3;
  const out = new Uint8Array(count);
  const palLen = 255;
  for (let i = 0, p = 0; i < count; i++, p += 3) {
    const r = rgb[p];
    const g = rgb[p + 1];
    const b = rgb[p + 2];
    const key = (r << 16) | (g << 8) | b;
    let idx = cache.get(key);
    if (idx === undefined) {
      let best = 0;
      let bestDist = Infinity;
      for (let c = 0; c < palLen; c++) {
        const dr = r - palette[c][0];
        const dg = g - palette[c][1];
        const db = b - palette[c][2];
        const dist = dr * dr * 3 + dg * dg * 4 + db * db * 2;
        if (dist < bestDist) {
          bestDist = dist;
          best = c;
          if (dist === 0) break;
        }
      }
      idx = best;
      cache.set(key, idx);
    }
    out[i] = idx;
  }
  return out;
}

// --- Pure Node.js GIF89a LZW encoder (dirty-rect delta frames) ---
function lzwCompress(indices, minCodeSize = 8) {
  const clearCode = 1 << minCodeSize;
  const eoiCode = clearCode + 1;
  let codeSize = minCodeSize + 1;
  let nextCode = eoiCode + 1;
  let dict = new Map();

  const outBytes = [];
  let bitBuf = 0;
  let bitCount = 0;

  const emit = (code) => {
    bitBuf |= code << bitCount;
    bitCount += codeSize;
    while (bitCount >= 8) {
      outBytes.push(bitBuf & 0xff);
      bitBuf >>= 8;
      bitCount -= 8;
    }
  };

  emit(clearCode);

  if (indices.length > 0) {
    let prefix = indices[0];
    for (let i = 1; i < indices.length; i++) {
      const k = indices[i];
      const key = (prefix << 8) | k;
      const existing = dict.get(key);
      if (existing !== undefined) {
        prefix = existing;
      } else {
        emit(prefix);
        if (nextCode < 4096) {
          dict.set(key, nextCode++);
          if (nextCode > (1 << codeSize) && codeSize < 12) {
            codeSize++;
          }
        } else {
          emit(clearCode);
          dict = new Map();
          codeSize = minCodeSize + 1;
          nextCode = eoiCode + 1;
        }
        prefix = k;
      }
    }
    emit(prefix);
  }
  emit(eoiCode);
  if (bitCount > 0) {
    outBytes.push(bitBuf & 0xff);
  }

  // Wrap in GIF sub-blocks (max 255 bytes each)
  const blocks = [Buffer.from([minCodeSize])];
  for (let i = 0; i < outBytes.length; i += 255) {
    const slice = outBytes.slice(i, i + 255);
    blocks.push(Buffer.from([slice.length, ...slice]));
  }
  blocks.push(Buffer.from([0x00]));
  return Buffer.concat(blocks);
}

function encodeGif89a(width, height, indexedFrames, delaysMs, palette) {
  const chunks = [];
  const header = Buffer.alloc(13);
  header.write('GIF89a', 0, 'ascii');
  header.writeUInt16LE(width, 6);
  header.writeUInt16LE(height, 8);
  // Global color table flag=1, color res=7, sort=0, size=7 (256 colors)
  header[10] = 0b11110111;
  header[11] = 0;
  header[12] = 0;
  chunks.push(header);

  const gct = Buffer.alloc(256 * 3);
  for (let i = 0; i < 256; i++) {
    gct[i * 3] = palette[i][0];
    gct[i * 3 + 1] = palette[i][1];
    gct[i * 3 + 2] = palette[i][2];
  }
  chunks.push(gct);

  // NETSCAPE2.0 infinite loop extension
  chunks.push(Buffer.from([
    0x21, 0xff, 0x0b,
    ...Buffer.from('NETSCAPE2.0', 'ascii'),
    0x03, 0x01, 0x00, 0x00, 0x00,
  ]));

  const transIndex = 255;
  const virtualCanvas = new Uint8Array(width * height);

  for (let f = 0; f < indexedFrames.length; f++) {
    const curr = indexedFrames[f];
    const delayCs = Math.max(2, Math.round(delaysMs[f] / 10));

    let minX = 0, minY = 0, maxX = width - 1, maxY = height - 1;
    let useTrans = false;

    if (f > 0) {
      minX = width;
      minY = height;
      maxX = -1;
      maxY = -1;
      for (let y = 0; y < height; y++) {
        const row = y * width;
        for (let x = 0; x < width; x++) {
          const i = row + x;
          if (curr[i] !== virtualCanvas[i]) {
            if (x < minX) minX = x;
            if (x > maxX) maxX = x;
            if (y < minY) minY = y;
            if (y > maxY) maxY = y;
          }
        }
      }
      if (maxX < minX) {
        // Identical frame: merge into previous frame's delay? No, write 1x1 transparent pixel.
        minX = 0; minY = 0; maxX = 0; maxY = 0;
      }
      useTrans = true;
    }

    const subW = maxX - minX + 1;
    const subH = maxY - minY + 1;
    const subData = new Uint8Array(subW * subH);
    let dp = 0;
    for (let y = minY; y <= maxY; y++) {
      const row = y * width;
      for (let x = minX; x <= maxX; x++) {
        const i = row + x;
        const idx = curr[i];
        if (useTrans && idx === virtualCanvas[i]) {
          subData[dp++] = transIndex;
        } else {
          subData[dp++] = idx;
          virtualCanvas[i] = idx;
        }
      }
    }

    const gce = Buffer.alloc(8);
    gce[0] = 0x21;
    gce[1] = 0xf9;
    gce[2] = 0x04;
    // Disposal=1 (do not dispose), transparent flag=useTrans?1:0
    gce[3] = (1 << 2) | (useTrans ? 1 : 0);
    gce.writeUInt16LE(delayCs, 4);
    gce[6] = transIndex;
    gce[7] = 0x00;
    chunks.push(gce);

    const imgDesc = Buffer.alloc(10);
    imgDesc[0] = 0x2c;
    imgDesc.writeUInt16LE(minX, 1);
    imgDesc.writeUInt16LE(minY, 3);
    imgDesc.writeUInt16LE(subW, 5);
    imgDesc.writeUInt16LE(subH, 7);
    imgDesc[9] = 0x00;
    chunks.push(imgDesc);

    chunks.push(lzwCompress(subData, 8));
  }

  chunks.push(Buffer.from([0x3b]));
  return Buffer.concat(chunks);
}

async function waitTwoRafs(cdp) {
  await cdp.send('Runtime.evaluate', {
    expression: 'new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))',
    awaitPromise: true,
    returnByValue: true,
  });
}

async function renderTheme(cdp, theme, keyRows, timeline, outPath, previewDir) {
  const html = buildSceneHtml(theme, keyRows);
  const { frameTree } = await cdp.send('Page.getFrameTree');
  await cdp.send('Page.setDocumentContent', {
    frameId: frameTree.frame.id,
    html,
  });
  await cdp.send('Runtime.evaluate', {
    expression: 'document.fonts.ready.then(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))))',
    awaitPromise: true,
    returnByValue: true,
  });

  const bgRgb = hexToRgb(theme.outer);
  const decodedFrames = [];
  const delaysMs = [];

  for (let i = 0; i < timeline.length; i++) {
    const f = timeline[i];
    await cdp.send('Runtime.evaluate', {
      expression: `window.__setFrame(${JSON.stringify(f)})`,
      returnByValue: true,
    });
    await waitTwoRafs(cdp);
    const shot = await cdp.send('Page.captureScreenshot', { format: 'png' });
    const pngBuf = Buffer.from(shot.data, 'base64');
    if (previewDir && f.tag && ['composing', 'toggle', 'final'].includes(f.tag)) {
      fs.writeFileSync(path.join(previewDir, `${theme.name}-${f.tag}.png`), pngBuf);
    }
    const decoded = decodePng(pngBuf, bgRgb);
    if (decoded.width !== WIDTH || decoded.height !== HEIGHT) {
      throw new Error(`Captured frame size mismatch: ${decoded.width}x${decoded.height}, expected ${WIDTH}x${HEIGHT}`);
    }
    decodedFrames.push(decoded.rgb);
    delaysMs.push(f.durationMs);
  }

  const palette = buildPalette(decodedFrames, 255);
  const cache = new Map();
  const indexedFrames = decodedFrames.map((rgb) => quantizeFrame(rgb, palette, cache));
  const gifBuf = encodeGif89a(WIDTH, HEIGHT, indexedFrames, delaysMs, palette);
  fs.mkdirSync(path.dirname(outPath), { recursive: true });
  fs.writeFileSync(outPath, gifBuf);
  const totalSec = (delaysMs.reduce((a, b) => a + b, 0) / 1000).toFixed(2);
  console.log(`OK: ${path.relative(REPO_ROOT, outPath)} (${WIDTH}x${HEIGHT}, ${timeline.length} frames, ${totalSec}s, ${(gifBuf.length / 1024).toFixed(1)} KB)`);
}

async function verifyGifInBrowser(cdp, gifPath, bgColor, outPng) {
  const b64 = fs.readFileSync(gifPath).toString('base64');
  const html = `<!doctype html><html><body style="margin:0;padding:16px;background:${bgColor};display:flex;align-items:center;justify-content:center;width:${WIDTH + 32}px;height:${HEIGHT + 32}px;box-sizing:border-box;"><img src="data:image/gif;base64,${b64}" width="${WIDTH}" height="${HEIGHT}" style="display:block;"></body></html>`;
  await cdp.send('Emulation.setDeviceMetricsOverride', {
    width: WIDTH + 32,
    height: HEIGHT + 32,
    deviceScaleFactor: 1,
    mobile: false,
  });
  const { frameTree } = await cdp.send('Page.getFrameTree');
  await cdp.send('Page.setDocumentContent', {
    frameId: frameTree.frame.id,
    html,
  });
  await cdp.send('Runtime.evaluate', {
    expression: 'new Promise(r => { const img = document.querySelector("img"); if (img.complete) requestAnimationFrame(() => requestAnimationFrame(r)); else img.onload = () => requestAnimationFrame(() => requestAnimationFrame(r)); })',
    awaitPromise: true,
    returnByValue: true,
  });
  const shot = await cdp.send('Page.captureScreenshot', { format: 'png' });
  fs.writeFileSync(outPng, Buffer.from(shot.data, 'base64'));
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (opts.previewDir) fs.mkdirSync(opts.previewDir, { recursive: true });
  if (opts.verifyGifDir) fs.mkdirSync(opts.verifyGifDir, { recursive: true });

  const { byCode } = loadSpec();
  const steps = runSimulation();
  const timeline = buildTimeline(steps, byCode);
  const keyRows = buildKeycapModel(byCode);
  const browserPath = findBrowser();

  const userDataDir = fs.mkdtempSync(path.join(os.tmpdir(), 'colemak-demo-gif-'));
  let proc = null;
  let cdp = null;
  try {
    const launched = await launchBrowser(browserPath, userDataDir);
    proc = launched.proc;
    cdp = await CdpClient.connect(launched.wsUrl);
    await cdp.send('Page.enable');
    await cdp.send('Emulation.setDeviceMetricsOverride', {
      width: WIDTH,
      height: HEIGHT,
      deviceScaleFactor: 1,
      mobile: false,
    });

    const lightOut = path.join(REPO_ROOT, 'assets', 'readme', 'demo-light.gif');
    const darkOut = path.join(REPO_ROOT, 'assets', 'readme', 'demo-dark.gif');
    await renderTheme(cdp, THEMES.light, keyRows, timeline, lightOut, opts.previewDir);
    await renderTheme(cdp, THEMES.dark, keyRows, timeline, darkOut, opts.previewDir);

    if (opts.verifyGifDir) {
      await verifyGifInBrowser(cdp, lightOut, '#ffffff', path.join(opts.verifyGifDir, 'verify-light-gif.png'));
      await verifyGifInBrowser(cdp, darkOut, '#0d1117', path.join(opts.verifyGifDir, 'verify-dark-gif.png'));
      console.log(`OK: GIF round-trip verification PNGs written to ${opts.verifyGifDir}`);
    }
  } finally {
    if (cdp) cdp.close();
    if (proc && !proc.killed) {
      proc.kill();
      await new Promise((r) => setTimeout(r, 300));
    }
    fs.rmSync(userDataDir, { recursive: true, force: true });
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
