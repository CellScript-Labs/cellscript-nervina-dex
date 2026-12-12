// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { encodeLockEntryWitness, entryWitnessContracts } from '../target/native-sdk/src/index.ts'

const expected = [['owner', 'Hash'], ['setup', 'u8'], ['quote', 'u128'], ['unit', 'Hash']]
const {locks: [unlock]} = JSON.parse(readFileSync('target/artifacts/native.elf.meta.json', 'utf8'))
assert.deepEqual(unlock.params.map(p => [p.name, p.ty]), expected)
assert.ok(unlock.params.every(p => p.source === 'lock_args' && p.lock_args_data_source))
assert.ok(unlock.effects.context_reads.every(r => r.access !== 'witness'))
const entries = entryWitnessContracts.entries
assert.equal(entries.length, 1)
assert.equal(entries[0].kind, 'lock')
assert.deepEqual(entries[0].params.map(p => [p.name, p.type]), expected)
assert.ok(entries[0].params.every(p => p.encoding === 'runtime'))
// A lock_args-only order must leave the wallet's physical witness untouched.
assert.equal(encodeLockEntryWitness('unlock', []).byteLength, 0)
assert.throws(() => encodeLockEntryWitness('unlock', [1]))
const {native} = JSON.parse(readFileSync('docs/native-signed.json','utf8'))
for (const stage of ['filled','cancelled']) {
  assert.equal(native[stage].tx.witnesses[0], '0x')
  assert.notEqual(native[stage].tx.witnesses[1], '0x')
}
