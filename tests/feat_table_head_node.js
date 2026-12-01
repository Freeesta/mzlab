// The `table_entry` of the table bridge over the START of a file only (a .mzfeat chosen from disk: the page reads the header and the meta, never a column):
// any read past the meta fails. Prints the entry (see tests/test_feat_table_wasm.py). usage: node feat_table_head_node.js <pkg dir> <table.mzfeat> <name>
const fs = require("fs");
const path = require("path");
const [pkg, table, name] = process.argv.slice(2);
const w = require(path.join(pkg, "mzlab_feat_table_wasm.js"));
const bytes = fs.readFileSync(table);
const end = 16 + Number(bytes.readBigUInt64LE(8));
const read = (_, off, len) => { if (off + len > end) throw new Error("read past the meta"); return new Uint8Array(bytes.subarray(off, off + len)); };
process.stdout.write(w.table_entry(read, bytes.length, name, ""));
