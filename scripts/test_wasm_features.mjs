#!/usr/bin/env node
// Smoke-test CSV, JSON, and structured diagnostics through the wasm bridge.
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
};

let failed = false;
for (const [name, expected] of Object.entries(cases)) {
  const result = evaluate(expected.source);
  if (expected.code) {
    const code = result.diagnostics?.[0]?.code;
    const ok = result.ok === false && code === expected.code;
    console.log(`${name}: ${ok ? "PASS" : "FAIL"} code=${code}`);
    failed ||= !ok;
  } else {
    const ok = result.ok === true && result.stdout === expected.stdout;
    console.log(`${name}: ${ok ? "PASS" : "FAIL"} stdout=${JSON.stringify(result.stdout)}`);
    failed ||= !ok;
  }
}
if (failed) {
  process.exit(1);
}
console.log("wasm features: PASS");
