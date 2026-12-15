// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'

const read = file => JSON.parse(readFileSync(file, 'utf8'))
const rows = read('independent.json')
assert.deepEqual(rows, read('compiled.json'))
const names = rows.original.map(([name]) => name)
assert.equal(new Set(names).size, 35)
const summary = {}

for (const shape of ['original', 'flat', 'tagged']) {
    const elf = readFileSync(shape + '.elf')
    const digest = createHash('sha256').update(elf).digest('hex')
    const cases = rows[shape]
    assert.equal(cases.length, 35)
    for (const [i, [name, test]] of cases.entries()) {
        assert.equal(name, names[i])
        assert.equal(test.elf_sha256, digest)
        assert.equal(test.elf_bytes, elf.length)
        assert(Number.isInteger(test.exit))
        for (const metric of ['instructions', 'group_cycles', 'stack_bytes', 'touched_bytes']) {
            assert(Number.isSafeInteger(test[metric]) && test[metric] > 0, name + ' ' + metric)
        }
        for (const key of ['exit', 'tx_bytes', 'packed', 'script_hash', 'inputs', 'syscalls']) {
            assert(Object.hasOwn(test, key))
            assert.deepEqual(test[key], rows.original[i][1][key], [name, shape, key].join(' '))
        }
    }

    // Only independent mode emits a lowering record. The driver compares both ELFs.
    const { entries } = read(shape + '-independent.elf.lowering.json')
    assert(!entries.some(e => /paid_tokens|token_amount/.test(e.name)))
    const [lock, ...rest] = entries.filter(e => e.name === 'unlock')
    assert(lock && rest.length === 0)
    assert.equal(lock.outgoing_argument_bytes, 0)
    assert.equal(lock.fixed_result_calls?.length ?? 0, 0)
    assert(lock.frame_size_bytes > 0)
    const frame = lock.frame_size_bytes
    const sum = f => cases.reduce((a, [, row]) => a + f(row), 0)
    const max = key => Math.max(...cases.map(([, row]) => row[key]))
    const accepted = sum(row => Number(row.exit === 0))
    assert.equal(accepted, 14)
    summary[shape] = {
        cases: cases.length, accepted,
        cycles: sum(row => row.group_cycles),
        instructions: sum(row => row.instructions),
        ecalls: sum(row => Object.values(row.syscalls).reduce((a, b) => a + b, 0)),
        stack: max('stack_bytes'), guest: max('touched_bytes'), frame,
        elf: elf.length, sha: digest,
    }
}
assert(summary.tagged.frame <= summary.original.frame)
const diffs = rows.tagged.map(([name, tagged], i) => {
    const original = rows.original[i][1]
    const flat = rows.flat[i][1]
    assert(tagged.stack_bytes <= original.stack_bytes, name + ' baseline stack')
    assert(tagged.stack_bytes <= flat.stack_bytes, name + ' record stack')
    assert(tagged.group_cycles <= flat.group_cycles, name + ' record cycles')
    return [name, tagged.group_cycles - original.group_cycles, tagged.group_cycles - flat.group_cycles,
        tagged.stack_bytes - original.stack_bytes, tagged.stack_bytes - flat.stack_bytes]
})
const taggedDelta = ['name', 'cycles_vs_original', 'cycles_vs_flat', 'stack_vs_original', 'stack_vs_flat']
console.table(summary)
writeFileSync('summary.json', JSON.stringify({ summary, taggedDelta, diffs }, null, 2) + '\n')
