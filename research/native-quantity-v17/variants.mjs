// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'

const source = readFileSync('original.cell', 'utf8')
const start = source.indexOf('fn paid_tokens(')
const end = source.indexOf('\n}', start)
assert(start > 0 && end > start)
const helper = source.slice(start, end)
assert.equal(helper.match(/return false;/g)?.length, 3)
const amount = 'high * 18446744073709551616 + low'

for (const [name, type, reject, accept, consume] of [
    [
        'flat',
        'struct Quantity has fixed, serializable { accepted: bool, value: u128, }',
        'new Quantity { accepted: false, value: 0, }',
        'new Quantity { accepted: true, value: ' + amount + ', }',
        'result.accepted && result.value >= quote',
    ],
    [
        'tagged',
        'enum Quantity { Rejected, Accepted(u128), }',
        'Quantity::Rejected',
        'Quantity::Accepted(' + amount + ')',
        'match result { Quantity::Rejected => false, Quantity::Accepted(value) => value >= quote, }',
    ],
]) {
    const producer = helper
        .replace('fn paid_tokens(index: u64, unit: Hash, quote: u128) -> bool {',
            type + '\n\nfn token_amount(index: u64, unit: Hash) -> Quantity {')
        .replaceAll('return false;', 'return ' + reject + ';')
        .replace('return ' + amount + ' >= quote;', 'return ' + accept + ';')
    const program = source.replace(helper, producer)
        .replace('if token { return paid_tokens(position, unit, quote); }',
            'if token {\n        let result = token_amount(position, unit);\n        return ' + consume + ';\n    }')
    assert(!program.includes('paid_tokens'))
    writeFileSync(name + '.cell', program)
}
