'use strict';
const { spawnSync } = require('node:child_process');

// Synchronous, local-only. Supply python and backend from trusted configuration.
function call(name, args, {method, backend = 'rattle', python = 'python3'} = {}) {
  if (!['rust', 'rattle'].includes(backend)) throw new TypeError('Unknown backend');
  if (typeof name !== 'string' || !Array.isArray(args)) throw new TypeError('Expected a name and positional arguments');
  const input = JSON.stringify({package:name, args, method}, (_, x) => {
    if (typeof x === 'number' && (!Number.isFinite(x) || (Number.isInteger(x) && !Number.isSafeInteger(x)))) {
      throw new RangeError('Unrepresentable input number');
    }
    return x;
  }) + '\n';
  const child = spawnSync(python, ['-m','rattle_interop','serve','-b',backend],
    {input, encoding:'utf8', timeout:90000, maxBuffer:64*1024*1024});
  if (child.error) throw child.error;
  if (child.status !== 0) throw new Error('Local Python adapter failed. Check the installation.');
  const result = JSON.parse(child.stdout, (_, x) => {
    if (typeof x === 'number' && Number.isInteger(x) && !Number.isSafeInteger(x)) {
      throw new RangeError('Unsafe result integer. Use Python instead.');
    }
    return x;
  });
  if (!result.ok) throw new Error(result.error);
  return result.result;
}

function distance(a,b,backend='rust') {
  if (typeof a !== 'string' || typeof b !== 'string') throw new TypeError('Expected two strings');
  if (!['rust', 'rattle'].includes(backend)) throw new TypeError('Unknown backend');
  return require('../../build/bridge.node').edit(a,b,backend==='rattle');
}
module.exports = {call,distance};
