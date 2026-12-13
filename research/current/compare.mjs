// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
const json = path => JSON.parse(readFileSync(path))
const control = json(new URL('../mixed-bundle/evidence.json', import.meta.url))
const rows = json(new URL('evidence.json', import.meta.url))
const [dir] = process.argv.slice(2)
const elf = readFileSync(dir + '/order.elf')
assert.equal(elf.length, 6104)
assert.equal(createHash('sha256').update(elf).digest('hex'), '9f3eb13ec4f010d8a7dc78873ae466c89127f546dc1a70b3d52bfaa63d6b1495')
assert.equal(json(dir + '/metadata.json').runtime.proof_plan.length, 23)
assert.equal(rows.length, 6)
assert.equal(control.length, rows.length)
for (const [index, row] of rows.entries()) {
  const previous = control[index]
  assert.equal(row.developer, 'compiled-source')
  assert.equal(row.architect, 'independent')
  assert.notEqual(row.transaction, previous.transaction)
  assert.notEqual(row.sha256, previous.sha256)
  assert.deepEqual(Object.keys(row.recipe.actions), Object.keys(previous.recipe.actions))
  for (const field of Object.keys(previous)) {
    if (['recipe', 'sha256', 'transaction'].includes(field)) continue
    assert.deepEqual(row[field], previous[field], row.step + '/' + field)
  }
}
console.log('Verified both assurance modes and the current executable across ' + rows.length + ' projections.')
