# DSA in Rust: 126 evenings, 7 PM to 9 PM

A fresh course that follows the [NeetCode roadmap](https://neetcode.io/roadmap) from top to bottom, then goes a little past it. Day 1 is **Monday 28 December 2026** and Day 126 is **Sunday 2 May 2027**. Every Sunday is a recap.

| | |
|---|---|
| Core problems | 217, about two an evening. These are the course. |
| Stretch problems | 108, only when you finish early or want more on a weekend. |
| Levels | **B** beginner (56), **I** intermediate (200), **A** advanced (69) |
| Sources | LeetCode and CSES. 138 of the NeetCode 150 are inside; the other 12 are in section 11. |
| Solutions | Brute force, better (if there is one), then optimal, for every problem (section 2) |
| Pattern guessing | Every evening, plus a longer drill on Sundays. The guide is [PATTERNS.md](PATTERNS.md). |
| Contests | Practice ones from Day 7, rated ones from Day 35 (section 7) |
| Progress | [PROGRESS.md](PROGRESS.md), filled in by Claude. |

Levels follow LeetCode's Easy, Medium and Hard. CSES has no levels, so those are set by hand.

---

## 1. Rules that keep you going

This plan is built to survive missed days.

1. **DSA has its own two hours**, 7 PM to 9 PM.
2. **Day numbers matter, dates do not.** Miss an evening and the next one simply takes the next day number. Never do two days in one evening to catch up.
3. **The 25-minute day counts.** On a bad evening, do only the warm-up or only the first core problem. That keeps the habit alive, and the rest moves to Sunday.
4. **After three or more missed days**, spend the first evening back only on old problems, then continue.
5. **Core is enough.** Stretch problems are never homework.
6. **Each phase is useful alone.** If you stop after Phase 3, you still have a solid base.

## 2. One evening

| Time | What happens |
|---|---|
| 7:00 to 7:15 | **Warm-up.** Solve one old problem again from an empty function. Claude picks it from the review queue. |
| 7:15 to 7:35 | **Idea.** One small runnable example. Guess the output, run it, then trace it. |
| 7:35 to 8:00 | **Core problem 1.** |
| 8:00 to 8:05 | Break. |
| 8:05 to 8:45 | **Core problem 2.** |
| 8:45 to 8:55 | **Guess the pattern.** Two new problem statements, no code. Name the pattern and the clue. |
| 8:55 to 9:00 | **Close.** Check the time and space cost under each function, run `cargo fmt`, tell Claude what was hard. |

If a core problem is marked **A**, it can take the whole hour. One finished **A** problem is a full day, and the other core problem goes to the review queue.

Every problem gets its own file in that day's folder, for example `day-001\src\bin\contains_duplicate.rs`. Solve it there first, then submit the optimal solution on LeetCode.

You type the code. Claude gives the example, the tests, hints and reviews. Write the type on every `let`.

### Three solutions for every problem

Write them in this order, as separate functions in the same file:

| Function | What it is | Time to spend |
|---|---|---|
| `x_brute` | The first idea that works, however slow | 5 to 8 minutes |
| `x_better` | A faster one that is not the best yet. **Skip it when there isn't one.** | whatever fits |
| `x_optimal` | The final solution | most of the time |

`x` is the problem's name, for example `two_sum_brute`, `two_sum_better`, `two_sum_optimal`.

1. Under each function, write its time and space cost.
2. Between two functions, answer one question: **what work does the slower one repeat?** The answer usually names the pattern.
3. The same tests run on all of them, so the brute force checks the optimal one.
4. **Submit only `x_optimal` on LeetCode.**
5. In re-solves, checkpoints and contests, say the brute force aloud and write only the optimal one.

If a brute force needs more than 8 minutes, describe it in a comment with its cost and move on.

## 3. When you are stuck

Thinking time before any hint: **B** 10 minutes, **I** 20 minutes, **A** 30 minutes. Then ask for one step at a time:

1. **Hint 1:** the name of the pattern.
2. **Hint 2:** the key idea in one sentence.
3. **Hint 3:** a skeleton with blanks.
4. **Solution:** read it, close it, and type it again from memory.

Needing a hint is normal. It only decides when the problem comes back.

## 4. Old problems come back

| How it went | It returns after |
|---|---|
| Solved alone, inside the time | It does not return |
| Solved alone, but slowly | 14 days |
| Needed a hint | 3 days, then 14 |
| Read the solution | 1 day, then 7, then 21 |

A problem leaves the queue when you solve it alone from an empty function.

## 5. Sundays (recap)

1. **Re-solve** (50 minutes): up to three problems from the review queue.
2. **Blind drill** (20 minutes): eight short statements with no topic names. Two minutes each: pattern, clue, expected cost.
3. **One unseen problem** (35 minutes): Claude picks it and does not say the topic. Some Sundays a contest replaces it (section 7).
4. **Look back** (15 minutes): which patterns you mixed up. These go into the look-alikes table in PATTERNS.md.

## 6. Checkpoints (Days 28, 56, 84, 112 and 126)

Two unseen problems, 35 minutes each, no hints. The final has three. Explain your plan aloud before you code, as in an interview.

You pass when you name every pattern correctly and fully solve all but one. If you do not pass, keep going: the next week's warm-ups come from the weak topic.

## 7. Contests and ranking

Contest times below were checked on 28 December 2026, in Indian time.

| Contest | When | Length |
|---|---|---|
| LeetCode Weekly | Every Sunday, 8:00 AM | 90 minutes, 4 problems |
| LeetCode Biweekly | Every second Saturday, 8:00 PM (next: 2 January) | 90 minutes, 4 problems |
| Codeforces | Changing days, usually 8:05 or 8:15 PM | 2 hours or more |

| Stage | What you do | Aim |
|---|---|---|
| Days 7, 14, 21 | A **past** Weekly as a virtual contest, problems 1 and 2 only, 45 minutes. It replaces the unseen problem and is not rated. | Finish problem 1 calmly |
| From Day 35 | The **live, rated** LeetCode Weekly on Sunday morning. On checkpoint Sundays it is optional. | Problems 1 and 2 by Day 63 |
| From Day 91 | Weekly, plus the Biweekly if you want it. On that Saturday do the 25-minute day at 7 PM; the full lesson moves to the next evening. | Problems 1, 2 and 3 by Day 126 |
| After Day 126 | Codeforces, starting with Div. 3 and Div. 4 rounds. They start inside your DSA hours, so they wait until the course ends. | A steady rating |

Rules that raise a rating:

1. **Read all four problems first** (3 minutes). Start with the easiest.
2. **Test the edge cases before you submit.** A wrong answer adds a time penalty.
3. **Solve one more afterwards.** On Sunday evening, solve the first problem you missed. This teaches more than the contest itself, and it replaces the unseen problem.
4. **Log it.** If you missed a problem because you did not see the pattern, it goes into section 9 of PATTERNS.md.
5. **No help while a contest is live**, from Claude or any other AI. It breaks the rules, and the rating would not be yours. Bring the problems here after it ends.
6. **Look at the trend over ten contests**, not at one bad Sunday.

## 8. How this follows the NeetCode map

| NeetCode box | Days |
|---|---|
| Arrays & Hashing | 1 to 13 |
| Two Pointers | 15 to 18 |
| Stack | 19 to 24 |
| Sliding Window | 25 to 29 |
| Binary Search | 30 to 34 |
| Linked List | 36 to 41 |
| Trees | 43 to 48 |
| Tries | 50 to 51 |
| Heap / Priority Queue | 52 to 55 |
| Backtracking | 57 to 62 |
| Graphs | 64 to 72 |
| 1-D Dynamic Programming | 73 to 83 |
| Intervals | 85 to 87 |
| Greedy | 88 to 90 |
| Advanced Graphs | 92 to 99 |
| 2-D Dynamic Programming | 100 to 106 |
| Bit Manipulation | 107 to 111 |
| Math & Geometry | 113 to 118 |
| *Not on the map:* strings, range queries, flow | 120 to 125 |

---

## 9. Day by day

† means LeetCode has no Rust editor for it, or it needs a paid account. Solve it only in this project, with tests from Claude.

The table names the pattern, so read only today's row. Guessing is the skill you are training.

### Phase 1: Foundations (Days 1 to 14)

Arrays, hashing, prefix sums, sorting. Mon 28 Dec to Sun 10 Jan.

| Day | Date | Learn | Rust you meet | Core | Stretch |
|---|---|---|---|---|---|
| 1 | Mon 28 Dec | **Big O, sort first, hash set**. Count steps, not seconds. Trade memory for speed. | slices, `to_vec`, `sort_unstable`, `HashSet` | **B** [217 Contains Duplicate](https://leetcode.com/problems/contains-duplicate/)<br>**B** [1 Two Sum](https://leetcode.com/problems/two-sum/) | **B** [219 Contains Duplicate II](https://leetcode.com/problems/contains-duplicate-ii/) |
| 2 | Tue 29 Dec | **Counting with a map**. Frequency map, fixed 26-slot array instead of a map | `HashMap`, `entry().or_insert(0)`, `bytes()` | **B** [242 Valid Anagram](https://leetcode.com/problems/valid-anagram/)<br>**B** [387 First Unique Character in a String](https://leetcode.com/problems/first-unique-character-in-a-string/) | **I** [451 Sort Characters By Frequency](https://leetcode.com/problems/sort-characters-by-frequency/) |
| 3 | Wed 30 Dec | **Grouping by a key**. Turn 'are these alike?' into 'do they share a key?' | arrays and tuples as map keys, `into_values` | **I** [49 Group Anagrams](https://leetcode.com/problems/group-anagrams/)<br>**I** [36 Valid Sudoku](https://leetcode.com/problems/valid-sudoku/) | **B** [205 Isomorphic Strings](https://leetcode.com/problems/isomorphic-strings/) |
| 4 | Thu 31 Dec | **Counting sort, bucket sort**. Sort by count when values are small, O(n) sorting | `Vec<Vec<T>>`, `sort_by_key`, `Reverse` | **I** [347 Top K Frequent Elements](https://leetcode.com/problems/top-k-frequent-elements/)<br>**B** [1122 Relative Sort Array](https://leetcode.com/problems/relative-sort-array/) | **I** [274 H-Index](https://leetcode.com/problems/h-index/) |
| 5 | Fri 1 Jan | **Prefix sums**. Answer any range sum in O(1), prefix from both sides | `iter().sum()`, structs with `new` | **B** [303 Range Sum Query - Immutable](https://leetcode.com/problems/range-sum-query-immutable/)<br>**I** [238 Product of Array Except Self](https://leetcode.com/problems/product-of-array-except-self/) | **B** [724 Find Pivot Index](https://leetcode.com/problems/find-pivot-index/) |
| 6 | Sat 2 Jan | **Prefix sum with a map**. Count subarrays by looking up `current - k` | `rem_euclid` for negative remainders | **I** [560 Subarray Sum Equals K](https://leetcode.com/problems/subarray-sum-equals-k/)<br>**I** [974 Subarray Sums Divisible by K](https://leetcode.com/problems/subarray-sums-divisible-by-k/) | **I** [525 Contiguous Array](https://leetcode.com/problems/contiguous-array/) |
| 7 | Sun 3 Jan | **Recap**: hashing and prefix sums | | Re-solve, blind drill, one unseen problem (section 5) | |
| 8 | Mon 4 Jan | **Recursion, merge sort**. Base case, trust the smaller call, divide and conquer, counting inversions | `split_at`, recursion on slices | **B** [88 Merge Sorted Array](https://leetcode.com/problems/merge-sorted-array/)<br>**I** [912 Sort an Array](https://leetcode.com/problems/sort-an-array/) | **A** [493 Reverse Pairs](https://leetcode.com/problems/reverse-pairs/) |
| 9 | Tue 5 Jan | **Quick sort, quickselect, Dutch flag**. Partitioning, three-way partition, k-th item without a full sort | `swap`, `select_nth_unstable` | **I** [75 Sort Colors](https://leetcode.com/problems/sort-colors/)<br>**I** [215 Kth Largest Element in an Array](https://leetcode.com/problems/kth-largest-element-in-an-array/) | **I** [324 Wiggle Sort II](https://leetcode.com/problems/wiggle-sort-ii/) |
| 10 | Wed 6 Jan | **Difference arrays, 2D prefix sums**. Many range updates in O(1) each, rectangle sums | 2D vectors, `usize` (size_t, the index type) and `i32` (int) casts | **I** [1109 Corporate Flight Bookings](https://leetcode.com/problems/corporate-flight-bookings/)<br>**I** [304 Range Sum Query 2D - Immutable](https://leetcode.com/problems/range-sum-query-2d-immutable/) | **I** [2536 Increment Submatrices by One](https://leetcode.com/problems/increment-submatrices-by-one/) |
| 11 | Thu 7 Jan | **Kadane**. Best subarray ending here, best so far | `max`, `min`, `fold` | **B** [121 Best Time to Buy and Sell Stock](https://leetcode.com/problems/best-time-to-buy-and-sell-stock/)<br>**I** [53 Maximum Subarray](https://leetcode.com/problems/maximum-subarray/) | **I** [918 Maximum Sum Circular Subarray](https://leetcode.com/problems/maximum-sum-circular-subarray/) |
| 12 | Fri 8 Jan | **Sequences, marking in place**. Start only at a sequence's first item, use the array itself as the map | `contains`, `unsigned_abs` | **B** [448 Find All Numbers Disappeared in an Array](https://leetcode.com/problems/find-all-numbers-disappeared-in-an-array/)<br>**I** [128 Longest Consecutive Sequence](https://leetcode.com/problems/longest-consecutive-sequence/) | **A** [41 First Missing Positive](https://leetcode.com/problems/first-missing-positive/) |
| 13 | Sat 9 Jan | **Majority vote, custom ordering**. Boyer-Moore vote, sorting with your own rule | `sort_by`, `cmp`, `then_with` | **B** [169 Majority Element](https://leetcode.com/problems/majority-element/)<br>**I** [179 Largest Number](https://leetcode.com/problems/largest-number/) | **I** [229 Majority Element II](https://leetcode.com/problems/majority-element-ii/) |
| 14 | Sun 10 Jan | **Recap**: sorting, Kadane, custom order | | Re-solve, blind drill, one unseen problem (section 5) | |

### Phase 2: Straight-line structures (Days 15 to 42)

Two pointers, stack, sliding window, binary search, linked list. Mon 11 Jan to Sun 7 Feb.

| Day | Date | Learn | Rust you meet | Core | Stretch |
|---|---|---|---|---|---|
| 15 | Mon 11 Jan | **Two pointers from both ends**. Why moving one pointer never skips the answer | `as_bytes`, `is_ascii_alphanumeric` | **B** [125 Valid Palindrome](https://leetcode.com/problems/valid-palindrome/)<br>**I** [167 Two Sum II - Input Array Is Sorted](https://leetcode.com/problems/two-sum-ii-input-array-is-sorted/) | **B** [680 Valid Palindrome II](https://leetcode.com/problems/valid-palindrome-ii/) |
| 16 | Tue 12 Jan | **Sort, then two pointers**. Fix one, move two, skip duplicates | `while` loops with `usize` (size_t, the index type) | **I** [11 Container With Most Water](https://leetcode.com/problems/container-with-most-water/)<br>**I** [15 3Sum](https://leetcode.com/problems/3sum/) | **I** [18 4Sum](https://leetcode.com/problems/4sum/) |
| 17 | Wed 13 Jan | **Read and write pointers**. Edit an array in place in one pass | `&mut Vec`, `truncate`, `dedup` | **B** [26 Remove Duplicates from Sorted Array](https://leetcode.com/problems/remove-duplicates-from-sorted-array/)<br>**I** [80 Remove Duplicates from Sorted Array II](https://leetcode.com/problems/remove-duplicates-from-sorted-array-ii/) | **B** [283 Move Zeroes](https://leetcode.com/problems/move-zeroes/) |
| 18 | Thu 14 Jan | **Harder two pointers**. Limit by the smaller side, pairing, next permutation | `reverse` on a slice part | **I** [881 Boats to Save People](https://leetcode.com/problems/boats-to-save-people/)<br>**A** [42 Trapping Rain Water](https://leetcode.com/problems/trapping-rain-water/) | **I** [31 Next Permutation](https://leetcode.com/problems/next-permutation/) |
| 19 | Fri 15 Jan | **Stack basics**. Match the latest open thing, store extra state per item | `Vec` as a stack, `push`, `pop`, `last` | **B** [20 Valid Parentheses](https://leetcode.com/problems/valid-parentheses/)<br>**I** [155 Min Stack](https://leetcode.com/problems/min-stack/) | **B** [1047 Remove All Adjacent Duplicates In String](https://leetcode.com/problems/remove-all-adjacent-duplicates-in-string/) |
| 20 | Sat 16 Jan | **Stacks for expressions**. Evaluate, nested decode, calculator with signs | enums for tokens, `match` on `u8` (unsigned byte) | **I** [150 Evaluate Reverse Polish Notation](https://leetcode.com/problems/evaluate-reverse-polish-notation/)<br>**I** [394 Decode String](https://leetcode.com/problems/decode-string/) | **A** [224 Basic Calculator](https://leetcode.com/problems/basic-calculator/) |
| 21 | Sun 17 Jan | **Recap**: two pointers and stacks | | Re-solve, blind drill, one unseen problem (section 5) | |
| 22 | Mon 18 Jan | **Monotonic stack**. Next greater item in O(n) | `while let Some(&top)` | **B** [496 Next Greater Element I](https://leetcode.com/problems/next-greater-element-i/)<br>**I** [739 Daily Temperatures](https://leetcode.com/problems/daily-temperatures/) | **I** [503 Next Greater Element II](https://leetcode.com/problems/next-greater-element-ii/) |
| 23 | Tue 19 Jan | **Monotonic stack, hard**. Largest rectangle, contribution of each item | sentinel values, storing indexes | **I** [853 Car Fleet](https://leetcode.com/problems/car-fleet/)<br>**A** [84 Largest Rectangle in Histogram](https://leetcode.com/problems/largest-rectangle-in-histogram/) | **I** [907 Sum of Subarray Minimums](https://leetcode.com/problems/sum-of-subarray-minimums/) |
| 24 | Wed 20 Jan | **Queue, circular queue, deque**. Two stacks make a queue, ring buffer | `VecDeque`, `%` for wrapping | **B** [232 Implement Queue using Stacks](https://leetcode.com/problems/implement-queue-using-stacks/)<br>**I** [622 Design Circular Queue](https://leetcode.com/problems/design-circular-queue/) | **I** [641 Design Circular Deque](https://leetcode.com/problems/design-circular-deque/) |
| 25 | Thu 21 Jan | **Fixed-size window**. Add one, remove one | `windows(k)`, comparing arrays | **B** [643 Maximum Average Subarray I](https://leetcode.com/problems/maximum-average-subarray-i/)<br>**I** [567 Permutation in String](https://leetcode.com/problems/permutation-in-string/) | **I** [438 Find All Anagrams in a String](https://leetcode.com/problems/find-all-anagrams-in-a-string/) |
| 26 | Fri 22 Jan | **Longest valid window**. Grow right, shrink left while broken | window state in a map or array | **I** [3 Longest Substring Without Repeating Characters](https://leetcode.com/problems/longest-substring-without-repeating-characters/)<br>**I** [424 Longest Repeating Character Replacement](https://leetcode.com/problems/longest-repeating-character-replacement/) | **I** [1004 Max Consecutive Ones III](https://leetcode.com/problems/max-consecutive-ones-iii/) |
| 27 | Sat 23 Jan | **Shortest window, counting windows**. Shrink while still valid, exactly k = at most k minus at most k-1 | `i32::MAX` (largest int) as 'not found' | **I** [209 Minimum Size Subarray Sum](https://leetcode.com/problems/minimum-size-subarray-sum/)<br>**A** [76 Minimum Window Substring](https://leetcode.com/problems/minimum-window-substring/) | **A** [992 Subarrays with K Different Integers](https://leetcode.com/problems/subarrays-with-k-different-integers/) |
| 28 | Sun 24 Jan | **Checkpoint 1**: everything from Days 1 to 27 | | Two unseen problems, timed (section 6) | |
| 29 | Mon 25 Jan | **Window maximum**. Monotonic deque | `front`, `back`, `pop_front`, `pop_back` | **I** [1438 Longest Continuous Subarray With Absolute Diff Less Than or Equal to Limit](https://leetcode.com/problems/longest-continuous-subarray-with-absolute-diff-less-than-or-equal-to-limit/)<br>**A** [239 Sliding Window Maximum](https://leetcode.com/problems/sliding-window-maximum/) | **A** [862 Shortest Subarray with Sum at Least K](https://leetcode.com/problems/shortest-subarray-with-sum-at-least-k/) |
| 30 | Tue 26 Jan | **Binary search, the right way**. One template, first true, lower and upper bound | `partition_point`, half-open ranges | **B** [704 Binary Search](https://leetcode.com/problems/binary-search/)<br>**I** [34 Find First and Last Position of Element in Sorted Array](https://leetcode.com/problems/find-first-and-last-position-of-element-in-sorted-array/) | **B** [35 Search Insert Position](https://leetcode.com/problems/search-insert-position/) |
| 31 | Wed 27 Jan | **Rotated arrays, peaks**. Find which half is sorted | `Ordering` in a `match` | **I** [153 Find Minimum in Rotated Sorted Array](https://leetcode.com/problems/find-minimum-in-rotated-sorted-array/)<br>**I** [33 Search in Rotated Sorted Array](https://leetcode.com/problems/search-in-rotated-sorted-array/) | **I** [162 Find Peak Element](https://leetcode.com/problems/find-peak-element/) |
| 32 | Thu 28 Jan | **Binary search on the answer**. Guess the answer, check it in O(n) | closures as the check function | **I** [875 Koko Eating Bananas](https://leetcode.com/problems/koko-eating-bananas/)<br>**I** [1011 Capacity To Ship Packages Within D Days](https://leetcode.com/problems/capacity-to-ship-packages-within-d-days/) | **A** [410 Split Array Largest Sum](https://leetcode.com/problems/split-array-largest-sum/) |
| 33 | Fri 29 Jan | **Search in a matrix and in time**. Flatten a grid, search by timestamp | `HashMap<String, Vec<_>>` | **I** [74 Search a 2D Matrix](https://leetcode.com/problems/search-a-2d-matrix/)<br>**I** [981 Time Based Key-Value Store](https://leetcode.com/problems/time-based-key-value-store/) | **I** [240 Search a 2D Matrix II](https://leetcode.com/problems/search-a-2d-matrix-ii/) |
| 34 | Sat 30 Jan | **Binary search, hard**. Partition two arrays, search over differences and real numbers | `i32::MIN` (smallest int), `f64` (double) | **B** [69 Sqrt(x)](https://leetcode.com/problems/sqrtx/)<br>**A** [4 Median of Two Sorted Arrays](https://leetcode.com/problems/median-of-two-sorted-arrays/) | **A** [719 Find K-th Smallest Pair Distance](https://leetcode.com/problems/find-k-th-smallest-pair-distance/) |
| 35 | Sun 31 Jan | **Recap**: windows and binary search | | Re-solve, blind drill, one unseen problem (section 5) | |
| 36 | Mon 1 Feb | **Linked list with `Box`**. Walk, build and reverse a list | `Option<Box<ListNode>>`, `take` (with a step-through drawing) | **B** [206 Reverse Linked List](https://leetcode.com/problems/reverse-linked-list/)<br>**B** [21 Merge Two Sorted Lists](https://leetcode.com/problems/merge-two-sorted-lists/) | **B** [83 Remove Duplicates from Sorted List](https://leetcode.com/problems/remove-duplicates-from-sorted-list/) |
| 37 | Tue 2 Feb | **Dummy head, gap of n**. One fake node removes the special cases | `as_ref`, `as_mut`, `&mut Option<Box<_>>` | **B** [203 Remove Linked List Elements](https://leetcode.com/problems/remove-linked-list-elements/)<br>**I** [19 Remove Nth Node From End of List](https://leetcode.com/problems/remove-nth-node-from-end-of-list/) | **I** [2 Add Two Numbers](https://leetcode.com/problems/add-two-numbers/) |
| 38 | Wed 3 Feb | **Fast and slow pointers**. Middle, cycle, cycle start (Floyd) | indexes as pointers | **B** [141 Linked List Cycle](https://leetcode.com/problems/linked-list-cycle/) †<br>**I** [287 Find the Duplicate Number](https://leetcode.com/problems/find-the-duplicate-number/) | **B** [876 Middle of the Linked List](https://leetcode.com/problems/middle-of-the-linked-list/) |
| 39 | Thu 4 Feb | **Split, reverse, merge**. Combine three small list tools | moving nodes out with `take` | **B** [234 Palindrome Linked List](https://leetcode.com/problems/palindrome-linked-list/)<br>**I** [143 Reorder List](https://leetcode.com/problems/reorder-list/) | **I** [24 Swap Nodes in Pairs](https://leetcode.com/problems/swap-nodes-in-pairs/) |
| 40 | Fri 5 Feb | **Lists stored in a `Vec`**. Doubly linked list by index, LRU cache | arena pattern, `Rc<RefCell<_>>` compared (with a drawing) | **I** [138 Copy List with Random Pointer](https://leetcode.com/problems/copy-list-with-random-pointer/) †<br>**I** [146 LRU Cache](https://leetcode.com/problems/lru-cache/) | **A** [460 LFU Cache](https://leetcode.com/problems/lfu-cache/) |
| 41 | Sat 6 Feb | **Linked list, hard**. Merge k lists, reverse a part | `BinaryHeap` first look, `Ord` for a struct | **I** [92 Reverse Linked List II](https://leetcode.com/problems/reverse-linked-list-ii/)<br>**A** [23 Merge k Sorted Lists](https://leetcode.com/problems/merge-k-sorted-lists/) | **A** [25 Reverse Nodes in k-Group](https://leetcode.com/problems/reverse-nodes-in-k-group/) |
| 42 | Sun 7 Feb | **Recap**: linked lists | | Re-solve, blind drill, one unseen problem (section 5) | |

### Phase 3: Trees and heaps (Days 43 to 56)

Trees, tries, heap / priority queue. Mon 8 Feb to Sun 21 Feb.

| Day | Date | Learn | Rust you meet | Core | Stretch |
|---|---|---|---|---|---|
| 43 | Mon 8 Feb | **Tree traversal**. Preorder, inorder, postorder, recursive and with a stack | `Option<Rc<RefCell<TreeNode>>>` (with a drawing) | **B** [104 Maximum Depth of Binary Tree](https://leetcode.com/problems/maximum-depth-of-binary-tree/)<br>**B** [226 Invert Binary Tree](https://leetcode.com/problems/invert-binary-tree/) | **B** [94 Binary Tree Inorder Traversal](https://leetcode.com/problems/binary-tree-inorder-traversal/) |
| 44 | Tue 9 Feb | **Answers that come up from children**. Return one thing, update another | `borrow()`, `as_ref`, helper functions | **B** [110 Balanced Binary Tree](https://leetcode.com/problems/balanced-binary-tree/)<br>**B** [543 Diameter of Binary Tree](https://leetcode.com/problems/diameter-of-binary-tree/) | **B** [572 Subtree of Another Tree](https://leetcode.com/problems/subtree-of-another-tree/) |
| 45 | Wed 10 Feb | **Level by level**. BFS with a queue, one level per loop | `Rc::clone`, `VecDeque` | **I** [102 Binary Tree Level Order Traversal](https://leetcode.com/problems/binary-tree-level-order-traversal/)<br>**I** [199 Binary Tree Right Side View](https://leetcode.com/problems/binary-tree-right-side-view/) | **I** [103 Binary Tree Zigzag Level Order Traversal](https://leetcode.com/problems/binary-tree-zigzag-level-order-traversal/) |
| 46 | Thu 11 Feb | **Binary search trees**. Valid range per node, sorted inorder, insert and delete | `i64` (long) limits, `Option` as 'no limit' | **I** [98 Validate Binary Search Tree](https://leetcode.com/problems/validate-binary-search-tree/)<br>**I** [230 Kth Smallest Element in a BST](https://leetcode.com/problems/kth-smallest-element-in-a-bst/) | **I** [450 Delete Node in a BST](https://leetcode.com/problems/delete-node-in-a-bst/) |
| 47 | Fri 12 Feb | **Build and serialize trees**. Preorder plus inorder, text to tree | iterators passed as `&mut` | **I** [105 Construct Binary Tree from Preorder and Inorder Traversal](https://leetcode.com/problems/construct-binary-tree-from-preorder-and-inorder-traversal/)<br>**A** [297 Serialize and Deserialize Binary Tree](https://leetcode.com/problems/serialize-and-deserialize-binary-tree/) | **I** [106 Construct Binary Tree from Inorder and Postorder Traversal](https://leetcode.com/problems/construct-binary-tree-from-inorder-and-postorder-traversal/) |
| 48 | Sat 13 Feb | **Paths and common ancestors**. Lowest common ancestor, best path through a node, prefix sums on a path | `Rc::ptr_eq`, map undo on the way back | **I** [236 Lowest Common Ancestor of a Binary Tree](https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-tree/)<br>**A** [124 Binary Tree Maximum Path Sum](https://leetcode.com/problems/binary-tree-maximum-path-sum/) | **I** [437 Path Sum III](https://leetcode.com/problems/path-sum-iii/) |
| 49 | Sun 14 Feb | **Recap**: trees | | Re-solve, blind drill, one unseen problem (section 5) | |
| 50 | Mon 15 Feb | **Trie**. Prefix tree, insert, search, prefix search | `[Option<Box<Node>>; 26]`, `Default` | **I** [208 Implement Trie (Prefix Tree)](https://leetcode.com/problems/implement-trie-prefix-tree/)<br>**I** [648 Replace Words](https://leetcode.com/problems/replace-words/) | **B** [14 Longest Common Prefix](https://leetcode.com/problems/longest-common-prefix/) |
| 51 | Tue 16 Feb | **Trie with search**. Wildcards, many words on a board at once | recursion with `&mut` board and trie | **I** [211 Design Add and Search Words Data Structure](https://leetcode.com/problems/design-add-and-search-words-data-structure/)<br>**A** [212 Word Search II](https://leetcode.com/problems/word-search-ii/) | **I** [1268 Search Suggestions System](https://leetcode.com/problems/search-suggestions-system/) |
| 52 | Wed 17 Feb | **Heap from scratch**. Sift up, sift down, build a heap in O(n), heap sort | `BinaryHeap` is a max-heap, `Reverse` | **B** [1046 Last Stone Weight](https://leetcode.com/problems/last-stone-weight/)<br>**B** [703 Kth Largest Element in a Stream](https://leetcode.com/problems/kth-largest-element-in-a-stream/) | **B** [506 Relative Ranks](https://leetcode.com/problems/relative-ranks/) |
| 53 | Thu 18 Feb | **Top k**. Keep k items, not n. Heap or quickselect? | `Ord` for your own struct | **I** [973 K Closest Points to Origin](https://leetcode.com/problems/k-closest-points-to-origin/)<br>**I** [692 Top K Frequent Words](https://leetcode.com/problems/top-k-frequent-words/) | **I** [1985 Find the Kth Largest Integer in the Array](https://leetcode.com/problems/find-the-kth-largest-integer-in-the-array/) |
| 54 | Fri 19 Feb | **Two heaps, greedy heap**. Running median, always take the most frequent | `peek`, `into_iter` on heaps | **I** [767 Reorganize String](https://leetcode.com/problems/reorganize-string/)<br>**A** [295 Find Median from Data Stream](https://leetcode.com/problems/find-median-from-data-stream/) | **A** [480 Sliding Window Median](https://leetcode.com/problems/sliding-window-median/) |
| 55 | Sat 20 Feb | **K-way merge, scheduling**. Smallest of k sorted sources, cooldowns | tuples in a heap | **I** [378 Kth Smallest Element in a Sorted Matrix](https://leetcode.com/problems/kth-smallest-element-in-a-sorted-matrix/)<br>**I** [621 Task Scheduler](https://leetcode.com/problems/task-scheduler/) | **A** [632 Smallest Range Covering Elements from K Lists](https://leetcode.com/problems/smallest-range-covering-elements-from-k-lists/) |
| 56 | Sun 21 Feb | **Checkpoint 2**: everything from Days 1 to 55 | | Two unseen problems, timed (section 6) | |

### Phase 4: Search (Days 57 to 72)

Backtracking, graphs. Mon 22 Feb to Tue 9 Mar.

| Day | Date | Learn | Rust you meet | Core | Stretch |
|---|---|---|---|---|---|
| 57 | Mon 22 Feb | **Backtracking: subsets**. Take or skip, choose, explore, undo | `&mut Vec` path, `path.clone()` | **I** [78 Subsets](https://leetcode.com/problems/subsets/)<br>**I** [90 Subsets II](https://leetcode.com/problems/subsets-ii/) | **B** [1863 Sum of All Subset XOR Totals](https://leetcode.com/problems/sum-of-all-subset-xor-totals/) |
| 58 | Tue 23 Feb | **Combinations**. Start index, reuse or not, skip equal siblings | helper with many parameters, or a struct | **I** [39 Combination Sum](https://leetcode.com/problems/combination-sum/)<br>**I** [40 Combination Sum II](https://leetcode.com/problems/combination-sum-ii/) | **I** [216 Combination Sum III](https://leetcode.com/problems/combination-sum-iii/) |
| 59 | Wed 24 Feb | **Permutations, valid strings**. Used markers, build only valid prefixes | `vec![false; n]`, `String` push and pop | **I** [46 Permutations](https://leetcode.com/problems/permutations/)<br>**I** [22 Generate Parentheses](https://leetcode.com/problems/generate-parentheses/) | **I** [47 Permutations II](https://leetcode.com/problems/permutations-ii/) |
| 60 | Thu 25 Feb | **Partitioning a string**. Cut here or later, digit to letters | string slices, `to_string` | **I** [17 Letter Combinations of a Phone Number](https://leetcode.com/problems/letter-combinations-of-a-phone-number/)<br>**I** [131 Palindrome Partitioning](https://leetcode.com/problems/palindrome-partitioning/) | **I** [93 Restore IP Addresses](https://leetcode.com/problems/restore-ip-addresses/) |
| 61 | Fri 26 Feb | **Search on a board**. Mark, go, unmark. N-Queens with three sets | direction arrays, `checked_add_signed` | **I** [79 Word Search](https://leetcode.com/problems/word-search/)<br>**A** [51 N-Queens](https://leetcode.com/problems/n-queens/) | **A** [52 N-Queens II](https://leetcode.com/problems/n-queens-ii/) |
| 62 | Sat 27 Feb | **Pruning**. Sort first, stop early, skip the same failure | early `return`, `any` | **I** [473 Matchsticks to Square](https://leetcode.com/problems/matchsticks-to-square/)<br>**I** [698 Partition to K Equal Sum Subsets](https://leetcode.com/problems/partition-to-k-equal-sum-subsets/) | **A** [37 Sudoku Solver](https://leetcode.com/problems/sudoku-solver/) |
| 63 | Sun 28 Feb | **Recap**: backtracking | | Re-solve, blind drill, one unseen problem (section 5) | |
| 64 | Mon 1 Mar | **Grid as a graph, DFS**. Flood fill, count areas, avoid deep recursion | grid helpers, explicit stack | **B** [733 Flood Fill](https://leetcode.com/problems/flood-fill/)<br>**I** [200 Number of Islands](https://leetcode.com/problems/number-of-islands/) | **I** [695 Max Area of Island](https://leetcode.com/problems/max-area-of-island/) |
| 65 | Tue 2 Mar | **BFS, shortest steps**. Why BFS finds the shortest path, many starts at once | `VecDeque<(usize, usize)>` (pairs of size_t) | **I** [994 Rotting Oranges](https://leetcode.com/problems/rotting-oranges/)<br>**I** [1091 Shortest Path in Binary Matrix](https://leetcode.com/problems/shortest-path-in-binary-matrix/) | **I** [542 01 Matrix](https://leetcode.com/problems/01-matrix/) |
| 66 | Wed 3 Mar | **Adjacency lists**. Components, visited set, copying a graph | `Vec<Vec<usize>>` (lists of size_t) | **I** [547 Number of Provinces](https://leetcode.com/problems/number-of-provinces/)<br>**I** [133 Clone Graph](https://leetcode.com/problems/clone-graph/) † | **I** [841 Keys and Rooms](https://leetcode.com/problems/keys-and-rooms/) |
| 67 | Thu 4 Mar | **Think backwards from the border**. Start from the answer side | several `visited` grids | **I** [130 Surrounded Regions](https://leetcode.com/problems/surrounded-regions/)<br>**I** [417 Pacific Atlantic Water Flow](https://leetcode.com/problems/pacific-atlantic-water-flow/) | **I** [1020 Number of Enclaves](https://leetcode.com/problems/number-of-enclaves/) |
| 68 | Fri 5 Mar | **Topological sort**. Kahn with in-degree, DFS with three colours | enums for node state | **I** [207 Course Schedule](https://leetcode.com/problems/course-schedule/)<br>**I** [210 Course Schedule II](https://leetcode.com/problems/course-schedule-ii/) | **I** [802 Find Eventual Safe States](https://leetcode.com/problems/find-eventual-safe-states/) |
| 69 | Sat 6 Mar | **Union-find**. Path compression, union by size | a `struct Dsu` with methods | **I** [684 Redundant Connection](https://leetcode.com/problems/redundant-connection/)<br>**I** [721 Accounts Merge](https://leetcode.com/problems/accounts-merge/) | **I** [1319 Number of Operations to Make Network Connected](https://leetcode.com/problems/number-of-operations-to-make-network-connected/) |
| 70 | Sun 7 Mar | **Recap**: graphs | | Re-solve, blind drill, one unseen problem (section 5) | |
| 71 | Mon 8 Mar | **Graphs you cannot see**. Each state is a node, each move an edge. Search from both ends | states as `String` or arrays in a `HashSet` | **I** [752 Open the Lock](https://leetcode.com/problems/open-the-lock/)<br>**A** [127 Word Ladder](https://leetcode.com/problems/word-ladder/) | **A** [773 Sliding Puzzle](https://leetcode.com/problems/sliding-puzzle/) |
| 72 | Tue 9 Mar | **Bipartite and cycles**. Two-colouring, walks where each node has one exit | `Option<bool>` colours | **I** [785 Is Graph Bipartite?](https://leetcode.com/problems/is-graph-bipartite/)<br>**I** [886 Possible Bipartition](https://leetcode.com/problems/possible-bipartition/) | **A** [2360 Longest Cycle in a Graph](https://leetcode.com/problems/longest-cycle-in-a-graph/) |

### Phase 5: Choices (Days 73 to 91)

1-D dynamic programming, intervals, greedy. Wed 10 Mar to Sun 28 Mar.

| Day | Date | Learn | Rust you meet | Core | Stretch |
|---|---|---|---|---|---|
| 73 | Wed 10 Mar | **Dynamic programming from zero**. Recursion, then memo, then table, then two variables | `Vec<Option<_>>` memo | **B** [70 Climbing Stairs](https://leetcode.com/problems/climbing-stairs/)<br>**B** [746 Min Cost Climbing Stairs](https://leetcode.com/problems/min-cost-climbing-stairs/) | **B** [509 Fibonacci Number](https://leetcode.com/problems/fibonacci-number/) |
| 74 | Thu 11 Mar | **Take or skip**. House robber, circles, turn values into indexes | tuples as DP state | **I** [198 House Robber](https://leetcode.com/problems/house-robber/)<br>**I** [213 House Robber II](https://leetcode.com/problems/house-robber-ii/) | **I** [740 Delete and Earn](https://leetcode.com/problems/delete-and-earn/) |
| 75 | Fri 12 Mar | **Unlimited coins**. Fewest coins, count orders | `checked_add`, `Option` min | **I** [322 Coin Change](https://leetcode.com/problems/coin-change/)<br>**I** [279 Perfect Squares](https://leetcode.com/problems/perfect-squares/) | **I** [377 Combination Sum IV](https://leetcode.com/problems/combination-sum-iv/) |
| 76 | Sat 13 Mar | **Cutting a string**. Ways to decode, word break | `HashSet<&str>`, slices | **I** [91 Decode Ways](https://leetcode.com/problems/decode-ways/)<br>**I** [139 Word Break](https://leetcode.com/problems/word-break/) | **A** [140 Word Break II](https://leetcode.com/problems/word-break-ii/) |
| 77 | Sun 14 Mar | **Recap**: one-dimensional DP so far | | Re-solve, blind drill, one unseen problem (section 5) | |
| 78 | Mon 15 Mar | **Longest increasing subsequence**. O(n^2), then O(n log n) with binary search | `partition_point` again | **I** [300 Longest Increasing Subsequence](https://leetcode.com/problems/longest-increasing-subsequence/)<br>**I** [673 Number of Longest Increasing Subsequence](https://leetcode.com/problems/number-of-longest-increasing-subsequence/) | **A** [354 Russian Doll Envelopes](https://leetcode.com/problems/russian-doll-envelopes/) |
| 79 | Tue 16 Mar | **Carry two values**. Track both the best and the worst | several `mut` values per step | **I** [376 Wiggle Subsequence](https://leetcode.com/problems/wiggle-subsequence/)<br>**I** [152 Maximum Product Subarray](https://leetcode.com/problems/maximum-product-subarray/) | **I** [1567 Maximum Length of Subarray With Positive Product](https://leetcode.com/problems/maximum-length-of-subarray-with-positive-product/) |
| 80 | Wed 17 Mar | **Palindromes**. Expand from the centre, palindrome table | `checked_sub`, slices | **I** [5 Longest Palindromic Substring](https://leetcode.com/problems/longest-palindromic-substring/)<br>**I** [647 Palindromic Substrings](https://leetcode.com/problems/palindromic-substrings/) | **A** [132 Palindrome Partitioning II](https://leetcode.com/problems/palindrome-partitioning-ii/) |
| 81 | Thu 18 Mar | **0/1 knapsack**. Each item once, why the loop goes backwards | `rev()` on ranges | **I** [416 Partition Equal Subset Sum](https://leetcode.com/problems/partition-equal-subset-sum/)<br>**I** [494 Target Sum](https://leetcode.com/problems/target-sum/) | **I** [1049 Last Stone Weight II](https://leetcode.com/problems/last-stone-weight-ii/) |
| 82 | Fri 19 Mar | **State machines**. Hold, sold, rest. Draw the states first | enums or named variables | **I** [714 Best Time to Buy and Sell Stock with Transaction Fee](https://leetcode.com/problems/best-time-to-buy-and-sell-stock-with-transaction-fee/)<br>**I** [309 Best Time to Buy and Sell Stock with Cooldown](https://leetcode.com/problems/best-time-to-buy-and-sell-stock-with-cooldown/) | **A** [188 Best Time to Buy and Sell Stock IV](https://leetcode.com/problems/best-time-to-buy-and-sell-stock-iv/) |
| 83 | Sat 20 Mar | **DP with binary search**. Best result that ends before I start | sort by end, `partition_point` | **I** [2008 Maximum Earnings From Taxi](https://leetcode.com/problems/maximum-earnings-from-taxi/)<br>**A** [1235 Maximum Profit in Job Scheduling](https://leetcode.com/problems/maximum-profit-in-job-scheduling/) | **A** [32 Longest Valid Parentheses](https://leetcode.com/problems/longest-valid-parentheses/) |
| 84 | Sun 21 Mar | **Checkpoint 3**: everything from Days 1 to 83 | | Two unseen problems, timed (section 6) | |
| 85 | Mon 22 Mar | **Merge and insert intervals**. Sort by start, compare with the last one | `last_mut`, `sort_by_key` | **I** [56 Merge Intervals](https://leetcode.com/problems/merge-intervals/)<br>**I** [57 Insert Interval](https://leetcode.com/problems/insert-interval/) | **I** [986 Interval List Intersections](https://leetcode.com/problems/interval-list-intersections/) |
| 86 | Tue 23 Mar | **Choosing intervals**. Sort by end, keep the one that ends first | greedy with one variable | **I** [435 Non-overlapping Intervals](https://leetcode.com/problems/non-overlapping-intervals/)<br>**I** [452 Minimum Number of Arrows to Burst Balloons](https://leetcode.com/problems/minimum-number-of-arrows-to-burst-balloons/) | **I** [646 Maximum Length of Pair Chain](https://leetcode.com/problems/maximum-length-of-pair-chain/) |
| 87 | Wed 24 Mar | **Line sweep**. Turn intervals into +1 and -1 events | event tuples, `BTreeMap` | **I** [1094 Car Pooling](https://leetcode.com/problems/car-pooling/)<br>**I** [253 Meeting Rooms II](https://leetcode.com/problems/meeting-rooms-ii/) † | **A** [1851 Minimum Interval to Include Each Query](https://leetcode.com/problems/minimum-interval-to-include-each-query/) |
| 88 | Thu 25 Mar | **Greedy reach**. Furthest reach, jumps as levels | simple loops, clear invariants | **I** [55 Jump Game](https://leetcode.com/problems/jump-game/)<br>**I** [45 Jump Game II](https://leetcode.com/problems/jump-game-ii/) | **I** [1024 Video Stitching](https://leetcode.com/problems/video-stitching/) |
| 89 | Fri 26 Mar | **Greedy with a proof**. Swap argument: why the local choice is safe | `BTreeMap` first and last keys | **I** [134 Gas Station](https://leetcode.com/problems/gas-station/)<br>**I** [846 Hand of Straights](https://leetcode.com/problems/hand-of-straights/) | **I** [406 Queue Reconstruction by Height](https://leetcode.com/problems/queue-reconstruction-by-height/) |
| 90 | Sat 27 Mar | **Greedy in two passes**. Left then right, last position, a range of possibilities | `zip`, `rev` | **I** [763 Partition Labels](https://leetcode.com/problems/partition-labels/)<br>**A** [135 Candy](https://leetcode.com/problems/candy/) | **I** [678 Valid Parenthesis String](https://leetcode.com/problems/valid-parenthesis-string/) |
| 91 | Sun 28 Mar | **Recap**: intervals and greedy | | Re-solve, blind drill, one unseen problem (section 5) | |

### Phase 6: Harder graphs and 2-D DP (Days 92 to 105)

Advanced graphs, 2-D dynamic programming. Mon 29 Mar to Sun 11 Apr.

| Day | Date | Learn | Rust you meet | Core | Stretch |
|---|---|---|---|---|---|
| 92 | Mon 29 Mar | **Dijkstra**. Shortest path with weights, stale heap entries | `BinaryHeap<Reverse<(u32, usize)>>` (unsigned int, size_t) | **I** [743 Network Delay Time](https://leetcode.com/problems/network-delay-time/)<br>**I** [1631 Path With Minimum Effort](https://leetcode.com/problems/path-with-minimum-effort/) | **I** [1514 Path with Maximum Probability](https://leetcode.com/problems/path-with-maximum-probability/) |
| 93 | Tue 30 Mar | **Dijkstra with a twist**. Limited stops, smallest maximum, counting paths | extra state in the heap | **I** [787 Cheapest Flights Within K Stops](https://leetcode.com/problems/cheapest-flights-within-k-stops/)<br>**A** [778 Swim in Rising Water](https://leetcode.com/problems/swim-in-rising-water/) | **I** [1976 Number of Ways to Arrive at Destination](https://leetcode.com/problems/number-of-ways-to-arrive-at-destination/) |
| 94 | Wed 31 Mar | **Bellman-Ford, Floyd-Warshall**. Negative edges, negative cycles, all pairs | `i64` (long) distances, three nested loops | **I** [1334 Find the City With the Smallest Number of Neighbors at a Threshold Distance](https://leetcode.com/problems/find-the-city-with-the-smallest-number-of-neighbors-at-a-threshold-distance/)<br>**A** [CSES High Score](https://cses.fi/problemset/task/1673) | **I** [CSES Shortest Routes II](https://cses.fi/problemset/task/1672) |
| 95 | Thu 1 Apr | **Minimum spanning tree**. Prim with a heap, Kruskal with union-find | reuse your `Dsu` | **I** [1584 Min Cost to Connect All Points](https://leetcode.com/problems/min-cost-to-connect-all-points/)<br>**I** [CSES Road Reparation](https://cses.fi/problemset/task/1675) | **A** [1489 Find Critical and Pseudo-Critical Edges in Minimum Spanning Tree](https://leetcode.com/problems/find-critical-and-pseudo-critical-edges-in-minimum-spanning-tree/) |
| 96 | Fri 2 Apr | **0-1 BFS and A-star**. Deque instead of a heap, a hint that points to the goal | `push_front` and `push_back` | **I** [1824 Minimum Sideway Jumps](https://leetcode.com/problems/minimum-sideway-jumps/)<br>**A** [1368 Minimum Cost to Make at Least One Valid Path in a Grid](https://leetcode.com/problems/minimum-cost-to-make-at-least-one-valid-path-in-a-grid/) | **A** [2290 Minimum Obstacle Removal to Reach Corner](https://leetcode.com/problems/minimum-obstacle-removal-to-reach-corner/) |
| 97 | Sat 3 Apr | **Bridges, strong components**. Low-link values (Tarjan), two DFS passes (Kosaraju) | struct holding DFS state | **I** [CSES Flight Routes Check](https://cses.fi/problemset/task/1682)<br>**A** [1192 Critical Connections in a Network](https://leetcode.com/problems/critical-connections-in-a-network/) | **A** [CSES Planets and Kingdoms](https://cses.fi/problemset/task/1683) |
| 98 | Sun 4 Apr | **Recap**: weighted and directed graphs | | Re-solve, blind drill, one unseen problem (section 5) | |
| 99 | Mon 5 Apr | **Euler path, hidden order**. Use every edge once (Hierholzer), topological sort from clues | `BTreeMap` or sorted `Vec` per node | **I** [2115 Find All Possible Recipes from Given Supplies](https://leetcode.com/problems/find-all-possible-recipes-from-given-supplies/)<br>**A** [332 Reconstruct Itinerary](https://leetcode.com/problems/reconstruct-itinerary/) | **A** [269 Alien Dictionary](https://leetcode.com/problems/alien-dictionary/) † |
| 100 | Tue 6 Apr | **DP on a grid**. Paths, cheapest path, solving from the end | 2D table, then one row | **I** [62 Unique Paths](https://leetcode.com/problems/unique-paths/)<br>**I** [64 Minimum Path Sum](https://leetcode.com/problems/minimum-path-sum/) | **A** [174 Dungeon Game](https://leetcode.com/problems/dungeon-game/) |
| 101 | Wed 7 Apr | **DP on two strings**. Common subsequence, edit distance | `n + 1` by `m + 1` tables | **I** [1143 Longest Common Subsequence](https://leetcode.com/problems/longest-common-subsequence/)<br>**I** [72 Edit Distance](https://leetcode.com/problems/edit-distance/) | **I** [583 Delete Operation for Two Strings](https://leetcode.com/problems/delete-operation-for-two-strings/) |
| 102 | Thu 8 Apr | **Two strings, hard**. Interleaving, counting matches, pattern matching | `bool` tables, `u64` (unsigned long) counts | **I** [97 Interleaving String](https://leetcode.com/problems/interleaving-string/)<br>**A** [115 Distinct Subsequences](https://leetcode.com/problems/distinct-subsequences/) | **A** [10 Regular Expression Matching](https://leetcode.com/problems/regular-expression-matching/) |
| 103 | Fri 9 Apr | **Two-dimensional knapsack**. Combinations or orders, two limits at once | loop order matters | **I** [518 Coin Change II](https://leetcode.com/problems/coin-change-ii/)<br>**I** [474 Ones and Zeroes](https://leetcode.com/problems/ones-and-zeroes/) | **A** [879 Profitable Schemes](https://leetcode.com/problems/profitable-schemes/) |
| 104 | Sat 10 Apr | **Interval DP**. Choose the last move, not the first | loops by length | **I** [516 Longest Palindromic Subsequence](https://leetcode.com/problems/longest-palindromic-subsequence/)<br>**A** [312 Burst Balloons](https://leetcode.com/problems/burst-balloons/) | **I** [1039 Minimum Score Triangulation of Polygon](https://leetcode.com/problems/minimum-score-triangulation-of-polygon/) |
| 105 | Sun 11 Apr | **Recap**: two-dimensional DP | | Re-solve, blind drill, one unseen problem (section 5) | |

### Phase 7: Bits and maths (Days 106 to 119)

Tree DP, bit manipulation, bitmask and digit DP, maths and geometry. Mon 12 Apr to Sun 25 Apr.

| Day | Date | Learn | Rust you meet | Core | Stretch |
|---|---|---|---|---|---|
| 106 | Mon 12 Apr | **DP on trees and DAGs**. Two values per node, memo on a grid | `Option` memo, tuple returns | **I** [337 House Robber III](https://leetcode.com/problems/house-robber-iii/)<br>**A** [329 Longest Increasing Path in a Matrix](https://leetcode.com/problems/longest-increasing-path-in-a-matrix/) | **A** [968 Binary Tree Cameras](https://leetcode.com/problems/binary-tree-cameras/) |
| 107 | Tue 13 Apr | **Bits: the basics**. AND, OR, XOR, shifts, lowest set bit | `&`, `|`, `^`, `>>`, `count_ones` | **B** [136 Single Number](https://leetcode.com/problems/single-number/)<br>**B** [191 Number of 1 Bits](https://leetcode.com/problems/number-of-1-bits/)<br>**B** [338 Counting Bits](https://leetcode.com/problems/counting-bits/) | **B** [190 Reverse Bits](https://leetcode.com/problems/reverse-bits/) |
| 108 | Wed 14 Apr | **Bits: tricks**. Add without plus, missing number, count bits per position | `wrapping_add`, `i32` to `u32` (int to unsigned int) casts | **B** [268 Missing Number](https://leetcode.com/problems/missing-number/)<br>**I** [371 Sum of Two Integers](https://leetcode.com/problems/sum-of-two-integers/) | **I** [137 Single Number II](https://leetcode.com/problems/single-number-ii/) |
| 109 | Thu 15 Apr | **XOR problems**. Split by one differing bit, XOR trie | trie with two children | **I** [260 Single Number III](https://leetcode.com/problems/single-number-iii/)<br>**I** [421 Maximum XOR of Two Numbers in an Array](https://leetcode.com/problems/maximum-xor-of-two-numbers-in-an-array/) | **A** [1707 Maximum XOR With an Element From Array](https://leetcode.com/problems/maximum-xor-with-an-element-from-array/) |
| 110 | Fri 16 Apr | **Bitmask DP**. A set stored in one integer, visiting all nodes | `1 << i`, walking all subsets of a mask | **I** [526 Beautiful Arrangement](https://leetcode.com/problems/beautiful-arrangement/)<br>**A** [847 Shortest Path Visiting All Nodes](https://leetcode.com/problems/shortest-path-visiting-all-nodes/) | **A** [CSES Elevator Rides](https://cses.fi/problemset/task/1653) |
| 111 | Sat 17 Apr | **Digit DP**. Count numbers up to n with a property | digits as `Vec<u8>` (list of unsigned bytes), memo keys | **I** [357 Count Numbers with Unique Digits](https://leetcode.com/problems/count-numbers-with-unique-digits/)<br>**A** [902 Numbers At Most N Given Digit Set](https://leetcode.com/problems/numbers-at-most-n-given-digit-set/) | **A** [2376 Count Special Integers](https://leetcode.com/problems/count-special-integers/) |
| 112 | Sun 18 Apr | **Checkpoint 4**: everything from Days 1 to 111 | | Two unseen problems, timed (section 6) | |
| 113 | Mon 19 Apr | **Matrix moves**. Rotate, spiral, mark in place | index maths, swapping cells | **I** [48 Rotate Image](https://leetcode.com/problems/rotate-image/)<br>**I** [54 Spiral Matrix](https://leetcode.com/problems/spiral-matrix/) | **I** [73 Set Matrix Zeroes](https://leetcode.com/problems/set-matrix-zeroes/) |
| 114 | Tue 20 Apr | **Number theory**. GCD, sieve of Eratosthenes, factorising | `step_by`, `while b != 0` | **B** [1071 Greatest Common Divisor of Strings](https://leetcode.com/problems/greatest-common-divisor-of-strings/)<br>**I** [204 Count Primes](https://leetcode.com/problems/count-primes/) | **I** [CSES Counting Divisors](https://cses.fi/problemset/task/1713) |
| 115 | Wed 21 Apr | **Fast power, combinations**. Modulo, inverse, nCr, matrix power | `u64` (unsigned long) and `% MOD` | **I** [50 Pow(x, n)](https://leetcode.com/problems/powx-n/)<br>**I** [CSES Binomial Coefficients](https://cses.fi/problemset/task/1079) | **A** [CSES Fibonacci Numbers](https://cses.fi/problemset/task/1722) |
| 116 | Thu 22 Apr | **Geometry**. Cross product, convex hull, points on a line | `i64` (long) maths, `atan2` avoided | **I** [CSES Point Location Test](https://cses.fi/problemset/task/2189)<br>**A** [587 Erect the Fence](https://leetcode.com/problems/erect-the-fence/) | **A** [149 Max Points on a Line](https://leetcode.com/problems/max-points-on-a-line/) |
| 117 | Fri 23 Apr | **Games and randomness**. Nim, winning states, reservoir sampling | the `rand` crate | **I** [CSES Nim Game I](https://cses.fi/problemset/task/1730)<br>**I** [398 Random Pick Index](https://leetcode.com/problems/random-pick-index/) | **I** [877 Stone Game](https://leetcode.com/problems/stone-game/) |
| 118 | Sat 24 Apr | **Numbers as digits, simulation**. Multiply strings, happy number, detect squares | digit arrays, `char::from` | **I** [43 Multiply Strings](https://leetcode.com/problems/multiply-strings/)<br>**I** [2013 Detect Squares](https://leetcode.com/problems/detect-squares/) | **B** [202 Happy Number](https://leetcode.com/problems/happy-number/) |
| 119 | Sun 25 Apr | **Recap**: bits, maths and geometry | | Re-solve, blind drill, one unseen problem (section 5) | |

### Phase 8: Beyond NeetCode (Days 120 to 126)

String algorithms, range queries, flow, final exam. Mon 26 Apr to Sun 2 May.

| Day | Date | Learn | Rust you meet | Core | Stretch |
|---|---|---|---|---|---|
| 120 | Mon 26 Apr | **String matching**. KMP prefix table, Z function | the prefix table as `Vec<usize>` (list of size_t) | **B** [28 Find the Index of the First Occurrence in a String](https://leetcode.com/problems/find-the-index-of-the-first-occurrence-in-a-string/)<br>**B** [459 Repeated Substring Pattern](https://leetcode.com/problems/repeated-substring-pattern/) | **A** [214 Shortest Palindrome](https://leetcode.com/problems/shortest-palindrome/) |
| 121 | Tue 27 Apr | **Rolling hash, Manacher**. Compare substrings in O(1), all palindromes in O(n) | `u64` (unsigned long) modular maths | **I** [187 Repeated DNA Sequences](https://leetcode.com/problems/repeated-dna-sequences/)<br>**A** [1044 Longest Duplicate Substring](https://leetcode.com/problems/longest-duplicate-substring/) | **A** [CSES Longest Palindrome](https://cses.fi/problemset/task/1111) |
| 122 | Wed 28 Apr | **Fenwick tree**. Point update with prefix sum, coordinate compression | lowest set bit again | **I** [307 Range Sum Query - Mutable](https://leetcode.com/problems/range-sum-query-mutable/)<br>**A** [315 Count of Smaller Numbers After Self](https://leetcode.com/problems/count-of-smaller-numbers-after-self/) | **I** [CSES Range Update Queries](https://cses.fi/problemset/task/1651) |
| 123 | Thu 29 Apr | **Segment tree**. Range minimum, lazy updates | a `struct SegTree` with recursion | **I** [CSES Dynamic Range Minimum Queries](https://cses.fi/problemset/task/1649)<br>**A** [CSES Range Updates and Sums](https://cses.fi/problemset/task/1735) | **A** [699 Falling Squares](https://leetcode.com/problems/falling-squares/) |
| 124 | Fri 30 Apr | **Binary lifting, sparse table**. Jump by powers of two, LCA in O(log n) | 2D jump table | **I** [CSES Company Queries I](https://cses.fi/problemset/task/1687)<br>**A** [CSES Company Queries II](https://cses.fi/problemset/task/1688) | **I** [CSES Static Range Minimum Queries](https://cses.fi/problemset/task/1647) |
| 125 | Sat 1 May | **Matching, flow, meet in the middle**. Augmenting paths, split the search in half | edge list with reverse edges | **A** [CSES School Dance](https://cses.fi/problemset/task/1696)<br>**A** [CSES Meet in the Middle](https://cses.fi/problemset/task/1628) | **A** [CSES Download Speed](https://cses.fi/problemset/task/1694) |
| 126 | Sun 2 May | **Final exam**: the whole course | | Three unseen problems, timed (section 6) | |

---

## 10. Every algorithm and technique, and its day

| Group | What is covered |
|---|---|
| Hashing and arrays | Frequency map (2), grouping by key (3), prefix sums (5), prefix sum with a map (6), difference array and 2D prefix sums (10), Kadane (11), marking in place (12), Boyer-Moore vote (13), coordinate compression (122) |
| Sorting | Counting and bucket sort (4), merge sort and counting inversions (8), quick sort, quickselect and three-way partition (9), custom order (13), heap sort (52) |
| Two pointers | From both ends (15), after sorting (16), read and write (17), next permutation (18), fast and slow (38) |
| Sliding window | Fixed (25), longest (26), shortest and exactly k (27), monotonic deque (29) |
| Stack and queue | Matching (19), expressions (20), monotonic stack (22, 23), ring buffer (24) |
| Binary search | First true (30), rotated (31), on the answer (32), 2D (33), partition and real numbers (34) |
| Linked list | Reverse and merge (36), dummy head (37), Floyd's cycle (38), LRU cache (40), k lists (41) |
| Trees | Traversals (43), values from children (44), BFS (45), search trees (46), build and serialize (47), common ancestor (48), binary lifting (124) |
| Tries and heaps | Trie (50, 51), XOR trie (109), heap from scratch (52), top k (53), two heaps (54), k-way merge (55) |
| Backtracking | Subsets (57), combinations (58), permutations (59), partitions (60), boards (61), pruning (62), meet in the middle (125) |
| Graph search | DFS (64), BFS from one or many starts (65), adjacency lists (66), reverse search (67), topological sort (68), union-find (69), search from both ends (71), bipartite and one-exit graphs (72) |
| Graph paths and structure | Dijkstra (92, 93), Bellman-Ford and Floyd-Warshall (94), Prim and Kruskal (95), 0-1 BFS and A-star (96), bridges, Tarjan and Kosaraju (97), Euler path (99), matching and max flow (125) |
| DP, one dimension | Memo to table (73), take or skip (74), unlimited knapsack (75), cutting strings (76), longest increasing subsequence (78), two values (79), palindromes (80), 0/1 knapsack (81), state machines (82), with binary search (83) |
| DP, more dimensions | Grids (100), two strings (101, 102), two limits (103), intervals (104), trees and DAGs (106), bitmask (110), digits (111) |
| Intervals and greedy | Merge (85), choose (86), line sweep (87), reach (88), swap proof (89), two passes (90) |
| Bits | Basics (107), tricks (108), XOR problems (109), subsets of a mask (110) |
| Maths | GCD and sieve (114), fast power, modular inverse, nCr and matrix power (115), cross product and convex hull (116), Nim and reservoir sampling (117) |
| Strings | KMP and Z (120), rolling hash and Manacher (121) |
| Range queries | Fenwick tree (122), segment tree with lazy updates (123), sparse table (124) |

**Left out on purpose:** suffix arrays and automata, heavy-light and centroid decomposition, Mo's algorithm, the convex hull trick, FFT and hand-written balanced trees. They belong mostly to programming contests. Add them after Day 126 if you want to compete.

## 11. Extra list

The 12 NeetCode 150 problems that are not in the day tables. Use them as warm-ups or on a free weekend:

271 Encode and Decode Strings †, 100 Same Tree, 235 Lowest Common Ancestor of a Binary Search Tree, 1448 Count Good Nodes in Binary Tree, 355 Design Twitter, 286 Walls and Gates †, 323 Number of Connected Components in an Undirected Graph †, 261 Graph Valid Tree †, 1899 Merge Triplets to Form Target Triplet, 252 Meeting Rooms †, 66 Plus One, 7 Reverse Integer.
