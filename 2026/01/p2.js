import fs from "node:fs";

const filePath = "p1.txt"

const file = fs.readFileSync(`./inputs/${filePath}`, 'utf8');
const lines = file.split("\n")

const nums = new Map();

for (const line of lines) {
  const num = parseInt(line);

  if (isNaN(num)) continue;

  if (nums.has(num))
    nums.set(num, nums.get(num) + 1);
  else 
    nums.set(num, 1);
}

let common = []

for (const [num, count] of nums) {
  
  if (common.length < 3) {
    common.push({num, count});
    continue;
  }

  let maxIdx = 0

  common.forEach((c, idx) => {
    const max = common[maxIdx]

    if (c.count > max.count) {
      maxIdx = idx;
    }
  })

  const max = common[maxIdx];
  if (max.count > count) {
    common[maxIdx] = {num, count};
  }
}

let total = 1;

for (const c of common) {
  total *= c.num;
}

console.log("Final: ", total)