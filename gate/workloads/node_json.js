const fs = require('fs'), c = require('crypto'); let h = 'x', o = {}; for (let i = 0; i < 300; i++) o['k' + i] = [i, String(i).repeat(4)];
let i = 0; function step() { o.i = i; const s = JSON.stringify(o).replace(/k(\d)/g, 'q$1'); h = c.createHash('sha256').update(h + s).digest('hex').slice(0, 16); fs.writeSync(1, i + ' ' + h + '\n'); i++; setTimeout(step, 3); } step();
