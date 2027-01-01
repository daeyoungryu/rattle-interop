'use strict';
const assert = require('node:assert/strict');
const {call,distance} = require('..');
for (const backend of (process.env.TC_RATTLE ? ['rust','rattle'] : ['rust'])) {
  for (const [a,b,d] of [['','',0],['kitten','sitting',3],['서울🙂','서울',2],['a\0b','ab',1],['\ud800','',1]]) {
    assert.equal(distance(a,b,backend),d);
  }
}
assert.throws(() => distance('1'.repeat(8193),''));
assert.throws(() => call('dtw', [[Infinity],[1]]),RangeError);
assert.throws(() => call('dtw', [[Number.MAX_SAFE_INTEGER+1],[1]]),RangeError);
if (process.argv.includes('--workers')) {
  for (const backend of ['rust','rattle']) {
    assert.deepEqual(call('edit', [[['한','한국'],['kitten','sitting']]], {backend}),[1,3]);
    assert.equal(call('dtw', [[0],[1,2]], {backend}),3);
    assert.throws(() => call('edit', [], {backend,method:'missing'}));
  }
}
console.log('Node tests passed');
