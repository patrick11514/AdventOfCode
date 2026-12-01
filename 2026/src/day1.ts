import { AutoMap, loadLines } from "./lib";

const lines = loadLines();

const map = new AutoMap<string, number>(0);

for (const line of lines) {
    const count = map.get(line);
    map.set(line, count + 1);
}

const sorted = map.entries().map(([a,b ]) => ([parseInt(a), b])).sort((a, b) => b[1] - a[1]).slice(0, 3)
console.log("Star 1:", sorted.reduce((a, b) => ([a[0] * b[0], 1]), [1, 1])[0])

const sorted_2 = map.entries().map(([a,b ]) => ([parseInt(a), b])).sort((a, b) => a[1] - b[1]).slice(0, 3)
console.log("Star 2:", sorted_2.reduce((a, b) => ([a[0] * b[0], 1]), [1, 1])[0])