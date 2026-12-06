// Dev tool: writes differential-test fixtures from the JavaScript reference implementation.
// Usage: node tools/gen_fuzz.js path/to/krutidev.js path/to/passages.js
// Output: tests/fixtures/fuzz_{k2u,u2k,detect}.{in,out}, one case per line (tests/differential.rs reads them).
const fs = require('fs'), path = require('path');
const K = require(path.resolve(process.argv[2]));
global.window = {}; require(path.resolve(process.argv[3]));
const passages = global.window.AS_PASSAGES;
let seed = 20261206;
function rnd() { seed |= 0; seed = seed + 0x6D2B79F5 | 0; let t = Math.imul(seed ^ seed >>> 15, 1 | seed); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }
const pick = a => a[Math.floor(rnd() * a.length)];
const str = (alpha, n) => { let s = ''; for (let i = 0; i < n; i++) s += pick(alpha); return s; };

const src = fs.readFileSync(process.argv[2], 'utf8');
const kdAlpha = [...new Set([...src.slice(src.indexOf('var PAIRS'), src.indexOf('function build')).matchAll(/\['((?:[^'\\]|\\.)+)',/g)].flatMap(m => [...eval("'" + m[1] + "'")]))]
  .concat([...'"\'  0123456789‘’“”']);
const devAlpha = []; for (let c = 0x900; c <= 0x97F; c++) devAlpha.push(String.fromCharCode(c));
const devCommon = [...'कखगघचछजझटठडढणतथदधनपफबभमयरलवशषसहािीुूृेैोौंँ्््््ऱःअआइईउऊएऐओऔ  '];
const devMixed = devCommon.concat([...'"\'(){}[]-–.,:;?!/ 0123456789‌‍abcक़ज़ड़ढ़फ़ऩऱऴ']);
const hiWords = passages.hi.map(p => p.text).join(' ').split(/\s+/);
const enWords = passages.en.map(p => p.text).join(' ').split(/\s+/);

const k2u = [], u2k = [], det = [];
for (let i = 0; i < 2500; i++) k2u.push(str(kdAlpha, 1 + Math.floor(rnd() * 24)));
for (let i = 0; i < 1500; i++) { const w = []; for (let j = 0; j < 1 + Math.floor(rnd() * 8); j++) w.push(pick(hiWords)); k2u.push(K.toKrutidev(w.join(' '))); u2k.push(w.join(' ')); }
for (let i = 0; i < 1500; i++) u2k.push(str(devCommon, 1 + Math.floor(rnd() * 24)));
for (let i = 0; i < 1500; i++) u2k.push(str(devMixed, 1 + Math.floor(rnd() * 24)));
for (let i = 0; i < 800; i++) u2k.push(str(devAlpha, 1 + Math.floor(rnd() * 16)));
for (let i = 0; i < 1500; i++) { const w = []; const n = 1 + Math.floor(rnd() * 7); for (let j = 0; j < n; j++) w.push(pick(rnd() < 0.5 ? enWords : hiWords.map ? K.toKrutidev(pick(hiWords)) : '')); det.push(w.join(' ')); }
for (let i = 0; i < 700; i++) { const w = []; for (let j = 0; j < 1 + Math.floor(rnd() * 7); j++) w.push(pick(enWords)); det.push(w.join(' ')); }
for (let i = 0; i < 700; i++) { const w = []; for (let j = 0; j < 1 + Math.floor(rnd() * 7); j++) w.push(K.toKrutidev(pick(hiWords))); det.push(w.join(' ')); }
for (let i = 0; i < 300; i++) det.push(str(kdAlpha.concat([...'aeiou  ']), 1 + Math.floor(rnd() * 30)));

const clean = a => a.map(s => s.replace(/[\n\r]/g, ' '));
const dir = path.join(__dirname, '..', 'tests', 'fixtures');
function write(name, ins, f) { ins = clean(ins); fs.writeFileSync(path.join(dir, name + '.in'), ins.join('\n') + '\n'); fs.writeFileSync(path.join(dir, name + '.out'), ins.map(f).join('\n') + '\n'); console.log(name, ins.length); }
write('fuzz_k2u', k2u, s => K.toUnicode(s));
write('fuzz_u2k', u2k, s => K.toKrutidev(s));
write('fuzz_detect', det, s => K.looksKrutidev(s) ? '1' : '0');
