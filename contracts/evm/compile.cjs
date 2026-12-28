const fs = require("node:fs");
const solc = require("solc");

const source = fs.readFileSync("contracts/evm/RevenueSplitter.sol", "utf8");
const input = {
  language: "Solidity",
  sources: {
    "RevenueSplitter.sol": { content: source },
  },
  settings: {
    outputSelection: {
      "*": {
        "*": ["abi", "evm.bytecode"],
      },
    },
  },
};

const output = JSON.parse(solc.compile(JSON.stringify(input)));
const errors = (output.errors || []).filter((entry) => entry.severity === "error");

if (errors.length) {
  for (const error of errors) process.stderr.write(error.formattedMessage);
  process.exit(1);
}

const contract = output.contracts["RevenueSplitter.sol"].RevenueSplitter;
console.log(`RevenueSplitter compiled (${contract.evm.bytecode.object.length / 2} bytecode bytes)`);
