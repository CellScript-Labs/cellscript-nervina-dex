// SPDX-License-Identifier: MIT
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import * as developer from '../../target/mixed-review/developer-sdk/src/index.ts'
import * as architect from '../../target/mixed-review/architect-sdk/src/index.ts'
const json = path => JSON.parse(readFileSync(path, 'utf8'))
const evidence = json('target/mixed-review/evidence.json')

for (const [mode, sdk] of [['developer', developer], ['architect', architect]]) {
  const [entry] = sdk.entryWitnessContracts.entries
  assert.equal(entry.kind, 'lock')
  assert.deepEqual(entry.params.map(p => [p.name, p.type]), [
    ['owner', 'Hash'], ['setup', 'u8'], ['quote', 'u128'], ['unit', 'Hash']
  ])
  assert.ok(entry.params.every(p => p.encoding === 'runtime'))
  assert.equal(sdk.encodeLockEntryWitness('unlock', []).length, 0)
  assert.throws(() => sdk.encodeLockEntryWitness('unlock', [1]))
  for (const [id, file] of [['first', 'signed'], ['alternate', 'alternate']]) {
    const archived = json(`docs/mixed-${file}.json`)
    for (const [stage, head] of [['filled', 1], ['settled', 0]]) {
      const prefix = `${id}-${stage}`
      const input = json(`target/mixed-review/${prefix}-${mode}.json`)
      const report = evidence.find(r => r.step === prefix)
      assert.equal(report.native_input, head)
      assert.equal(report.changed_slots_rejected_per_mode, head + 2)
      const {inputs, witnesses} = input.transaction
      assert.deepEqual(witnesses.map(s => s.raw.bytes), archived[stage].tx.witnesses)
      assert.deepEqual(report.witness_bytes, head === 1 ? [0, 0, 85] : [0, 85])
      assert.equal(input.roles[0].index, head)
      assert.deepEqual(input.artifacts[0].deployment.script, inputs[head].lock)
      const terms = Buffer.from(inputs[head].lock.args.slice(2), 'hex')
      assert.equal(terms.length, 81)
      assert.equal(terms[32], 0)
      assert.equal(terms.readBigUInt64LE(33), 2000000000n)
      assert.deepEqual(terms.subarray(41), Buffer.alloc(40))
    }
  }
}

assert.equal(evidence.length, 6)
const assets = json('docs/tokens.json')
for (const currency of ['nervina', 'standard']) {
  const receipt = assets[currency].filled
  for (const mode of ['developer', 'architect']) {
    const doc = json(`target/mixed-review/${currency}-filled-${mode}.json`)
    const {inputs, outputs, witnesses} = doc.transaction
    assert.deepEqual(witnesses.map(w => w.raw.bytes), receipt.tx.witnesses)
    assert.deepEqual(outputs.map(o => o.data), receipt.tx.outputs_data)
    for (const cell of outputs) assert.deepEqual(cell.type, inputs[2].type)
    const args = Buffer.from(inputs[1].lock.args.slice(2), 'hex')
    assert.equal(args[32], 2)
    assert.equal(args.readBigUInt64LE(33) + (args.readBigUInt64LE(41) << 64n), (1n << 72n) + 19n)
    const row = evidence.find(r => r.step === `${currency}-filled`)
    assert.equal(row.native_input, 1)
    assert.equal(row.bytes, 1087)
    assert.deepEqual(row.witness_bytes, [0,0,85])
    assert.equal(row.changed_slots_rejected_per_mode, 3)
    assert.equal(row.transaction, receipt.tx_hash)
  }
}
