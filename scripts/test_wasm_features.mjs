#!/usr/bin/env node
// Smoke-test CSV, JSON, the systems-language surface, and structured diagnostics through the wasm bridge.
import fs from "node:fs";

const wasmPath = process.argv[2] ?? "web/site/tc_wasm.wasm";
const wasm = fs.readFileSync(wasmPath);
const { instance } = await WebAssembly.instantiate(wasm, {});
const api = instance.exports;
const encoder = new TextEncoder();
const decoder = new TextDecoder();

function evaluate(source) {
  const bytes = encoder.encode(source);
  const pointer = api.tc_alloc(bytes.length);
  new Uint8Array(api.memory.buffer, pointer, bytes.length).set(bytes);
  let packed;
  try {
    packed = api.tc_eval(pointer, bytes.length, 20000000);
  } finally {
    api.tc_dealloc(pointer, bytes.length);
  }
  const resultPointer = Number(packed >> 32n);
  const resultLength = Number(packed & 0xffffffffn);
  const copy = new Uint8Array(api.memory.buffer, resultPointer, resultLength).slice();
  api.tc_dealloc(resultPointer, resultLength);
  return JSON.parse(decoder.decode(copy));
}

const cases = {
  csv: {
    source: [
      'Show csv row count of "name,score\\nAda,10\\n".',
      'Show csv cell 1, 1 of "name,city\\nAda,\\"Chennai, IN\\"\\n".',
      'Show csv column 1 sum of "name,score\\nAda,10\\nBob,20\\n".',
      "",
    ].join("\n"),
    stdout: "2\nChennai, IN\n30\n",
  },
  json: {
    source: [
      'Show json text "name" of "{\\"name\\": \\"Ada\\"}".',
      'Show json number "age" of "{\\"age\\": -42}".',
      'If json flag "active" of "{\\"active\\": true}", show "active".',
      'Show json item 1 of "[\\"a\\", \\"b\\"]".',
      'Show format json number "age" as 42.',
      "",
    ].join("\n"),
    stdout: 'Ada\n-42\nactive\nb\n"age": 42\n',
  },
  diagnostics: {
    source: "Printt 5.\n",
    code: "TC-E201",
  },
  floats: {
    source: [
      "Say 2.0.",
      "Say 3.14.",
      "Say 3.1623.",
      "Say -0.5.",
      "Say 0.0.",
      "",
    ].join("\n"),
    stdout: "2.0\n3.14\n3.1623\n-0.5\n0.0\n",
  },
  systems: {
    source: [
      "The total is 10.",
      "Add 5 to that.",
      "Show that.",
      'Show uppercase of "mixed Case".',
      'Show lowercase of "Mixed CASE".',
      "Show round 3.6.",
      "Show floor of 3.9.",
      "Show ceiling of 3.1.",
      "Show 2 raised to 8.",
      "Show 3 to the power of 4.",
      "Show square of 7.",
      "Show cube of 3.",
      'Write "englishell> ".',
      'Show "ready".',
      'Show error "warn".',
      "Show argument count.",
      'Show path exists "/tmp".',
      "",
    ].join("\n"),
    stdout: "15\nMIXED CASE\nmixed case\n4\n3\n4\n256\n81\n49\n27\nenglishell> ready\n1\nfalse\n",
    stderr: "warn\n",
  },
  os_sandbox: {
    source: [
      'Show environment variable "HOME".',
      "Show current directory.",
      'The entries are list directory "/tmp".',
      "Show the number of items in entries.",
      "",
    ].join("\n"),
    stdout: "\n\n0\n",
  },
  os_process_sandbox: {
    source: [
      'Show find executable "sh".',
      'Show run command "/bin/echo".',
      "Let args be List of TcString.",
      'Let got be capture output of "/bin/echo" with args.',
      "Show got.",
      "Let stages be List of TcString.",
      "Show run pipeline stages.",
      "Show ignore interrupt signal.",
      "Show restore interrupt signal.",
      "",
    ].join("\n"),
    stdout: "\n-1\n\n-1\n0\n0\n",
  },
  narrative_airport: {
    source: [
      "Gate 14 glowed pale under the midnight glass.",
      "",
      "They had five minutes left before boarding, and neither of them had found the courage to break the silence.",
      "",
      'As each minute slipped by, from the first down to the last, the departure board took another piece of the night away. For the first four, he could only look at her hands folding and smoothing his boarding pass, quietly counting each minute that was still theirs. When the fifth finally arrived, the overhead chime echoed through the terminal, and she whispered, "Text me the second you land."',
      "",
      "He lifted his backpack onto one shoulder, carried all five minutes past the glass, and didn't look back until the corridor turned.",
      "",
    ].join("\n"),
    stdout: "Text me the second you land.\n",
  },
  narrative_library: {
    source: [
      "She had 3 letters left on the oak desk. Dust moved slowly through the lamplight.",
      "",
      'As each letter opened from 1 to 3, the room held its breath. For the first two, she murmured, "Keep." When the third finally arrived, she whispered, "Burn."',
      "",
      "The drawer closed with a soft click.",
      "",
    ].join("\n"),
    stdout: "Keep.\nKeep.\nBurn.\n",
  },
  narrative_false_positives: {
    source: [
      "The old lantern hummed against the wind. Three coins left on the table caught the light.",
      "He did not dare to break the glass.",
      "There were two pages remaining in the book.",
      'Show "clean".',
      "",
    ].join("\n"),
    stdout: "clean\n",
  },
  narrative_lighthouse: {
    source: [
      "There were 4 lanterns along the stone pier. The sea was quiet.",
      "",
      'As each lantern flickered from the first to the last, the keeper counted the waves against the rocks. When the third arrived, he called, "Harbor clear." When the last arrived, he whispered, "All lights home."',
      "",
      "The wind carried the sound out to sea.",
      "",
    ].join("\n"),
    stdout: "Harbor clear.\nAll lights home.\n",
  },
  narrative_train: {
    source: [
      "He carried 6 tickets in his coat pocket. The corridor swayed under the night lamps.",
      "",
      "Neither of them dared to break the quiet.",
      "",
      'With every station from the first to the last, the train slowed and the platform lights slid past. When the second arrived, he said, "Tickets, please." When the last arrived, he whispered, "This is my stop."',
      "",
      "He stepped down into the cold air.",
      "",
    ].join("\n"),
    stdout: "Tickets, please.\nThis is my stop.\n",
  },
  narrative_kitchen: {
    source: [
      "There were 3 candles in the window. Snow gathered on the sill.",
      "",
      'Through every candle from the first to the last, the kitchen warmed by one small degree. For the remaining two, she stirred the pot and hummed to herself. When the second arrived, she said, "Almost ready." When the last arrived, she whispered, "Come to the table."',
      "",
      "The door opened on a gust of snow.",
      "",
    ].join("\n"),
    stdout: "Almost ready.\nCome to the table.\n",
  },
  natural_text_functions: {
    source: [
      "Publicly, to answer line (text), giving a whole number.",
      'If line is empty, show "empty" and give back 0.',
      'If line is not empty, show the rest of line after 5 and give back 0.',
      "Give back 3.",
      "",
      'Show answer "echo hello from grade 12".',
      'Show answer "echo ".',
      "",
    ].join("\n"),
    stdout: "hello from grade 12\n0\n\n0\n",
  },
  clean_paragraph_loop: {
    source: [
      "Publicly, to run the shell, giving a whole number.",
      "Let status start at 0.",
      "Repeat while true.",
      "If status is 2, give back status.",
      "Set status to status plus 1.",
      "",
      "Show run the shell.",
      "",
    ].join("\n"),
    stdout: "2\n",
  },
  prose_forms: {
    source: [
      "Start with total as 0 and bonus as 5.",
      "Add 5 to total.",
      'If total is 4, 5, or 6, show "small".',
      'Trim "  ok  " into clean.',
      "Show clean.",
      "For every number from 1 to 4.",
      "If number is 2, continue.",
      "Show number.",
      "",
    ].join("\n"),
    stdout: "small\nok\n1\n3\n4\n",
  },
};

function callHighlight(source) {
  const bytes = encoder.encode(source);
  const pointer = api.tc_alloc(bytes.length);
  new Uint8Array(api.memory.buffer, pointer, bytes.length).set(bytes);
  let packed;
  try {
    packed = api.tc_highlight(pointer, bytes.length);
  } finally {
    api.tc_dealloc(pointer, bytes.length);
  }
  const resultPointer = Number(packed >> 32n);
  const resultLength = Number(packed & 0xffffffffn);
  const copy = new Uint8Array(api.memory.buffer, resultPointer, resultLength).slice();
  api.tc_dealloc(resultPointer, resultLength);
  return JSON.parse(decoder.decode(copy));
}

let failed = false;
for (const [name, expected] of Object.entries(cases)) {
  const result = evaluate(expected.source);
  if (expected.code) {
    const code = result.diagnostics?.[0]?.code;
    const ok = result.ok === false && code === expected.code;
    console.log(`${name}: ${ok ? "PASS" : "FAIL"} code=${code}`);
    failed ||= !ok;
  } else {
    const ok =
      result.ok === true &&
      result.stdout === expected.stdout &&
      (expected.stderr === undefined || result.stderr === expected.stderr);
    console.log(
      `${name}: ${ok ? "PASS" : "FAIL"} stdout=${JSON.stringify(result.stdout)}` +
        (expected.stderr === undefined ? "" : ` stderr=${JSON.stringify(result.stderr)}`),
    );
    failed ||= !ok;
  }
}
const highlightSource = [
  "There were 2 bells above the door.",
  "Gate 14 glowed pale under the midnight glass.",
  'As each bell rang from the first to the last, the shopkeeper looked up. When the second finally arrived, she whispered, "Go."',
  "",
].join("\n");
const highlight = callHighlight(highlightSource).tokens ?? [];
const sceneLine = "Gate 14 glowed pale under the midnight glass.";
const sceneMarks = highlight.filter((token) => token.line === 1 && token.kind === "comment");
const punctuation = highlightSource.split("\n").map((line) => line.split(""));
const orphanPunctuation = highlight.some(
  (token) =>
    token.kind === "comment" &&
    token.len === 1 &&
    [".", "?", "!"].includes(punctuation[token.line]?.[token.start]),
);
const highlightOk =
  sceneMarks.length === 1 &&
  sceneMarks[0].len === sceneLine.length &&
  !orphanPunctuation &&
  highlight.some((token) => token.line === 2 && token.kind === "string") &&
  highlight.some((token) => token.line === 2 && token.kind === "comment" && token.len > 1);
console.log(
  `narrative_highlight: ${highlightOk ? "PASS" : "FAIL"} ` +
    JSON.stringify({ sceneMarks, orphanPunctuation }),
);
failed ||= !highlightOk;
if (failed) {
  process.exit(1);
}
console.log("wasm features: PASS");
