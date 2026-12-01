import fs from "node:fs";

const filePath = "p1.txt"

const file = fs.readFileSync(`./inputs/${filePath}`, 'utf8');
const lines = file.split("\n")

const nums = new Map();

for (const line of lines) {
  const num = parseInt(line);

  if (nums.has(num))
    nums.set(num, nums.get(num) + 1);
  else 
    nums.set(num, 1);
}


let common = []

for (const [num, count] of nums) {
  if (common.length < 3) {
    common.push({num, count});
  }

  for (const c of common) {
    if (c.count < count) {
      c.count = count;
      c.num = num
      break;
    }
  }
}

let total = 1;

for (const c of common) {
  total *= c.num;
}

console.log("Final: ", total)