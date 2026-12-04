// Runs F.splitPolarity of flow/lazy/flow-plan.js on plans and prints the resulting steps as JSON; see tests/test_flow_split_polarity.py. usage: node flow_split_polarity_node.js <repo root> <plan json>
const fs = require("fs"), path = require("path");
const root = process.argv[2], plan = JSON.parse(process.argv[3]);
globalThis.FLOW = { TYPES: {} };
new Function(fs.readFileSync(path.join(root, "flow/lazy/flow-plan.js"), "utf8")).call(globalThis);
const F = globalThis.FLOW, ids = [...plan.steps].map(s => F.splitPolarity(plan, s)).filter(Boolean);
process.stdout.write(JSON.stringify({ ids, steps: plan.steps }));
