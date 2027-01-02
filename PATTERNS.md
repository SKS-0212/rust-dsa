# How to guess the pattern

Most problems are a known technique in a costume. This guide helps you see through the costume. Rows for topics you have not reached yet will make sense later, so come back to it.

---

## Start here: how to answer in four steps

Use this for every pattern guess. The numbered sections below are for looking things up.

**Step 1. Solve the example by hand.** Use a pen, and watch what your hand does.

**Step 2. Find your action in this table.**

| Your hand... | Tool | Usual cost |
|---|---|---|
| picks the smallest, biggest, cheapest or closest | **sort first** | O(n log n) |
| puts **small whole numbers** in order (ages, ratings, up to about a million) | **counting sort**, one slot per value | O(n + number of slots) |
| checks "have I seen this?" | **`HashSet`** | O(n) |
| checks "have I seen this, and where?" | **`HashMap`**, value → index | O(n) |
| counts how many of each | **`HashMap`** counting, or 26 slots for `a` to `z` | O(n) |
| puts matching items into piles | **`HashMap`** grouping, key → list | O(n), times the cost of making one key |
| adds up **part of a list**, again and again | **prefix sums** (saved running totals): `prefix[right + 1] - prefix[left]` | O(n) once, then O(1) per question |
| counts **neighbours that add up to exactly `k`** | **prefix sum with a counting map**: look up `total - k` | O(n) |
| needs everything **except this one** | **prefix from both sides**: left product times right product | O(n) |

Claude adds a row when you learn a new pattern.

**Step 3. Test your choice.** If you chose a map, fill in all three blanks:

> *"The key is ___, the value is ___, and for each item I look up ___."*

One blank empty? Then it is not a map. Go back to step 2 and look at the first row again.

**Step 4. Say the full answer.**

> *"I think this is ___, because the problem says ___, and it costs O(___)."*

### Two worked examples

| Step | Digit Twins: size of the largest set of numbers with the same digits | The Gift Bag: lowest total price for `k` items |
|---|---|---|
| Example | `[112, 35, 211, 53, 121]` → 3 | `[8, 2, 5, 1]`, `k = 2` → 3 |
| 1. By hand | 112, 211, 121 in one pile, 35 and 53 in another | Take 1, the cheapest, then 2, the next cheapest |
| 2. Action | Putting matching items into piles | Picking the smallest |
| 3. Test | Key: sorted digits. Value: list of numbers. Look up: this number's sorted digits. **All three filled.** | Key: price. Value: count. Look up: nothing. **Not a map.** |
| 4. Answer | **`HashMap` grouping**, because of "same digits", O(n * k) for `k` digits | **Sort first**, because of "lowest total", O(n log n) |

### Your trap: sort or map

You chose a map instead of sorting on Days 1, 2 and 3, and got it right on Day 4. Before you say "map", ask:

- Do I need to **find** a value I already know? → set or map
- Do I need the **smallest, biggest or closest**, whatever it is? → sort first

---

## 1. Seven questions, in this order

The longer version, for harder problems.

Spend five minutes here before you type anything.

1. **What goes in, what comes out?** Say it in one sentence. Solve the example by hand.
2. **How big is `n`?** The limits tell you the allowed cost (section 2).
3. **What does it ask for?** Longest, count, all, minimum, yes or no, k-th (section 3).
4. **What is special about the input?** Sorted, only positive, a tree, a grid, small values.
5. **What is the slow solution?** Say it, with its cost.
6. **What work does it repeat?** The pattern is whatever removes that repeated work (section 4).
7. **What breaks it?** Empty, one item, all equal, negatives, overflow.

Then say one line aloud: *"I think this is ___, because ___, and it should cost O(___)."* If you cannot fill the second blank, you are guessing from the title.

## 2. The limits give it away

Rust does roughly 100 million simple steps per second.

| Largest `n` | Cost you can afford | Usual suspects |
|---|---|---|
| 10 to 12 | O(n!) | permutations, backtracking |
| 20 | O(2^n) | subsets, bitmask DP |
| 40 | O(2^(n/2)) | meet in the middle |
| 100 to 500 | O(n^3) | interval DP, Floyd-Warshall |
| 1,000 to 5,000 | O(n^2) | DP on two strings, all pairs |
| 100,000 | O(n log n) | sorting, heap, binary search, Fenwick or segment tree |
| 1,000,000 | O(n) | hash map, two pointers, window, prefix sums, monotonic stack |
| 1,000,000,000 or more | O(log n) or O(sqrt n) | binary search on the answer, maths, digit DP |

A limit on the **values** is a clue too. Values up to 100 suggest counting. A target sum up to 10,000 suggests knapsack.

## 3. Words that point to a pattern

| The problem says | Think of first |
|---|---|
| "seen before", "duplicate", "pair with sum", unsorted | hash map or set |
| "lowest total", "cheapest", "as many as possible", "closest together" | sort first |
| "sorted array" and a pair or triple | two pointers |
| "sorted", or "O(log n)" | binary search |
| "longest or shortest **subarray / substring** with..." | sliding window |
| "number of subarrays with sum k" | prefix sum and hash map |
| "many range sums", nothing changes | prefix sums |
| "many range updates", read once at the end | difference array |
| range questions **and** updates mixed | Fenwick tree or segment tree |
| "next greater", "previous smaller", "how many days until" | monotonic stack |
| "maximum of every window" | monotonic deque |
| "valid brackets", "undo the latest", "nested" | stack |
| "k largest", "k closest", "k most frequent" | heap of size k, or quickselect |
| "median while numbers arrive" | two heaps |
| "smallest maximum", "largest minimum", "least speed that works" | binary search on the answer |
| "all possible", "list every" | backtracking |
| "how many ways", "minimum cost", choices that affect later choices | dynamic programming |
| "**subsequence**" | dynamic programming, sometimes greedy |
| "fewest steps", every move costs the same | BFS |
| "cheapest path", moves have different costs | Dijkstra |
| "moves cost 0 or 1" | 0-1 BFS |
| "negative costs", "at most k stops" | Bellman-Ford |
| "prerequisites", "must come before" | topological sort |
| "connected", "same group", links added over time | union-find |
| "cheapest way to connect everything" | minimum spanning tree |
| "split into two groups with no conflict" | two-colouring |
| "starts with", "prefix", many words | trie |
| "overlapping", "meetings", start and end times | sort intervals, or line sweep |
| "how many at the same time" | line sweep, or a heap of end times |
| "appears once, the others twice", "no extra memory" | XOR |
| "how many numbers up to n have..." | digit DP |
| "find this text inside that text" | KMP, Z or rolling hash |

## 4. Repeated work, and what removes it

| The slow solution keeps... | Remove it with |
|---|---|
| searching for a value | hash map |
| adding up the same range | prefix sums |
| rebuilding a window from zero | sliding window |
| looking left or right for something bigger | monotonic stack |
| finding the smallest again and again | heap |
| solving the same smaller problem | memo or DP table |
| trying every answer from 1 upwards | binary search on the answer |
| walking the graph again to check a connection | union-find |
| comparing the same prefixes | trie, KMP or hashing |

## 5. Look-alikes

This is where most wrong guesses happen.

| Torn between | Ask | Then |
|---|---|---|
| Sliding window or prefix sum with a map | Does growing the window always push the sum one way? | Yes (no negatives): window. No (negatives): prefix sum with a map. |
| Hash map or sorting | Do I know the exact value I am looking for, or do I want the closest one? | Exact: map or set. Closest: sort. |
| Two pointers or hash map | Is it sorted, or may I sort? Do I need the original indexes? | Sorted: pointers. Need indexes: map. |
| Greedy or DP | Can I build a small case where the local best choice loses? | Found one: DP. Cannot, and a swap argument works: greedy. |
| Backtracking or DP | Do I need every solution, or only a count or a best? | Every one: backtracking. Count or best with repeated states: DP. |
| BFS or Dijkstra | Do all moves cost the same? | Yes: BFS. No: Dijkstra. |
| BFS or DFS | Does "nearest" or "fewest" matter? | Yes: BFS. Only reachability: either. |
| Union-find or DFS | Do links arrive over time? | Yes: union-find. One fixed graph: DFS. |
| Heap or sorting | Do I need the order of everything, or only k items? | Everything: sort. Only k, or data still arriving: heap. |
| Subarray or subsequence | Must the items be neighbours? | Neighbours: window, prefix sums, Kadane. Not: DP. |
| 0/1 or unlimited knapsack | Can I use an item again? | No: inner loop backwards. Yes: forwards. |
| Combinations or permutations | Is `[1, 2]` the same as `[2, 1]`? | Same: pass a start index. Different: use a "used" list. |
| Fenwick or segment tree | Is it a sum, or a min or max? Update one item or a range? | Sums, one item: Fenwick. Anything else: segment tree. |

**When two patterns both fit**, take the one with the simpler code that is still fast enough.

## 6. Problems with two patterns

Advanced problems usually join two techniques. Look for the outer one first.

| Outer | Inner | Example |
|---|---|---|
| Sort | two pointers | three numbers that add up to zero |
| Binary search on the answer | greedy check | ship packages within d days |
| Trie | backtracking on a board | find many words in a grid |
| Heap | greedy | task scheduler |
| Sort by end | DP and binary search | best-paid jobs that do not overlap |
| Bitmask | BFS | visit every node in the fewest steps |

## 7. Rust traps to check before you run

| Trap | Fix |
|---|---|
| `i - 1` on `usize` (size_t, the index type) panics at 0 | `checked_sub`, or loop from 1 |
| `left + right` or a sum overflows `i32` (int) | `left + (right - left) / 2`, or sum in `i64` (long) |
| `BinaryHeap` gives the **largest** first | wrap items in `Reverse` for the smallest |
| `s[i]` does not work on a `String` | `s.as_bytes()[i]` for plain English letters, otherwise collect the `char`s |
| `%` gives a negative result for negative numbers | `rem_euclid` |
| `f64` (double) cannot be sorted with `sort` | `sort_by` with `total_cmp` |
| Two `&mut` into the same `Vec` | `swap`, `split_at_mut`, or copy the value out first |
| Very deep recursion overflows the stack | an explicit stack in a `Vec` |
| `path` saved during backtracking keeps changing | push `path.clone()` |

## 8. Starter drill

Cover the answers. For each one, give the pattern, the clue and the cost.

1. Given daily temperatures, for each day say how many days until a warmer one.
2. A string of up to 100,000 letters. Find the longest part with no repeated letter.
3. An array with negative numbers. Count the subarrays that add up to `k`.
4. Bananas in piles and `h` hours. Find the slowest eating speed that still finishes.
5. Courses with prerequisites. Can you finish them all?
6. Coins of a few values. Pay an amount with the fewest coins.
7. A list of up to 10 different numbers. Print every ordering.
8. A grid with walls. Fewest steps from one corner to the other.
9. Numbers keep arriving. After each one, print the median.
10. Meetings with start and end times. How many rooms do you need?
11. Every number appears twice except one. Find it with no extra memory.
12. Friend links arrive one by one. After each, say how many separate groups remain.

<details>
<summary>Answers</summary>

| # | Pattern | Clue | Cost |
|---|---|---|---|
| 1 | Monotonic stack | "until a warmer one" is next greater | O(n) |
| 2 | Sliding window | longest substring with a rule | O(n) |
| 3 | Prefix sum with a map | negatives break the window | O(n) |
| 4 | Binary search on the answer | if a speed works, every faster one works | O(n log max) |
| 5 | Topological sort | "prerequisites" | O(V + E) |
| 6 | DP, unlimited knapsack | greedy fails: coins 1, 3, 4 and amount 6 | O(amount × coins) |
| 7 | Backtracking | "every", tiny `n` | O(n × n!) |
| 8 | BFS | fewest steps, equal cost | O(rows × columns) |
| 9 | Two heaps | median while data arrives | O(log n) each |
| 10 | Line sweep, or a heap of end times | how many at the same time | O(n log n) |
| 11 | XOR | pairs cancel, no memory | O(n) |
| 12 | Union-find | links arrive over time | almost O(1) each |

</details>

## 9. Your own mistakes

Claude adds a row each time a guess goes wrong. Read this list on Sundays.

| Date | Problem | Guessed | Was | The clue you missed |
|---|---|---|---|---|
| 28 Dec 2026 | Chess teams of two, smallest total difference | `HashMap` | Sort first | "Smallest difference" asks for the **closest** values, and sorting puts them next to each other. A map only finds an exact value. |
| 29 Dec 2026 | Most items on a budget | `HashMap` | Sort first | "Largest number of items" means buying the **cheapest first**, so the order matters. A map has no order. |
| 30 Dec 2026 | The Gift Bag, lowest total for k items | `HashMap` | Sort first | "Lowest total" means taking the **cheapest** items. Nothing is looked up, so there is no key. |
