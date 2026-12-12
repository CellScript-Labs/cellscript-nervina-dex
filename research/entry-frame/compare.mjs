// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

function read(arm, name) {
  return JSON.parse(readFileSync(new URL(`./${arm}/native-${name}.json`, import.meta.url)))
}

const before = read('control', 'orders')
const after = read('candidate', 'orders')
assert.deepEqual(after.upstream_wire_only, before.upstream_wire_only)
assert.equal(after.upstream_wire_only.length, 4)

for (const [set, size] of [['mapped', 25], ['native_wire_only', 6]]) {
  assert.equal(after[set].length, size)
  assert.equal(before[set].length, size)
  for (const [i, {native: a, ...ref}] of before[set].entries()) {
    const {native: b, ...actual} = after[set][i]
    assert.deepEqual(actual, ref)
    assert.equal(b.exit, a.exit)
    assert.equal(b.exit === 0, ref.upstream?.exit === 0)
    assert.equal(a.tx_bytes, b.tx_bytes)
    assert.equal(a.stack_bytes - b.stack_bytes, 4096)
    assert.ok(a.group_cycles > b.group_cycles)
    assert.equal(a.code_cell_shannons - b.code_cell_shannons, 536 * 1e8)
  }
}

for (const [arm, cycles, size, stack, touched, spends] of [
  ['control', 235916, 6640, 8624, 24576, [12002, 9370]],
  ['candidate', 229104, 6104, 4528, 20480, [11728, 9096]]
]) {
  const rows = read(arm, 'orders')
  const signed = read(arm, 'signed')
  const ledger = read(arm, 'ledger')
  assert.equal(signed.revision, readFileSync(new URL('../../node/ckb.rev', import.meta.url), 'utf8').trim())
  assert.equal(rows.mapped.filter(r => r.native.exit === 0).length, 11)
  assert.equal(rows.mapped.reduce((s, r) => s + r.native.group_cycles, 0), cycles)
  for (const {native} of [...rows.mapped, ...rows.native_wire_only]) {
    assert.equal('0x' + native.elf_sha256, signed.native.sha256)
    assert.equal(native.elf_bytes, size)
  }
  assert.equal(Math.max(...rows.mapped.map(r => r.native.stack_bytes)), stack)
  assert.equal(Math.max(...rows.mapped.map(r => r.native.touched_bytes)), touched)
  assert.deepEqual(ledger.map(r => r.profile), ['original', 'cellscript', 'native'])
  for (const {profile, spends: actual} of ledger) {
    const leg = signed[profile]
    for (const step of ['deployment', 'posted', 'filled', 'cancelled']) {
      assert.equal(leg[step].status.status, 'committed')
    }
    for (const step of ['underpayment', 'unsigned_fill', 'unsigned_cancel']) {
      assert.equal(leg[step].status, 'rejected')
      assert.equal(leg[step].matched_expected, true)
    }
    assert.deepEqual(actual.map(t => t.stage), ['filled', 'cancelled'])
    for (const {stage, order, cycles, wallet_cycles} of actual) {
      assert.equal('0x' + order.elf_sha256, leg.sha256)
      assert.equal(order.exit, 0)
      assert.equal(cycles, order.group_cycles + wallet_cycles)
      assert.equal(cycles, Number(leg[stage].cycles))
    }
    if (profile === 'native') {
      assert.deepEqual(actual.map(t => t.order.group_cycles), spends)
      assert.ok(actual.every(t => t.order.stack_bytes === stack))
    } else {
      const reference = read('control', 'ledger').find(r => r.profile === profile)
      const costs = a => a.map(({order: {script_hash, ...rest}}) => rest)
      assert.deepEqual(costs(actual), costs(reference.spends))
    }
  }
  console.log(arm, {cycles, size, stack, touched, spends})
}
