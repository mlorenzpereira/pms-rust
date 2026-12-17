# SNSoft Rust Playground curriculum (100 problems)

Format per line: id. title — key concepts — task idea

## Easy (1-35)
1. Hello, Rust — functions, String vs &str, format! — greet(name)
2. Add Two Numbers — i32, function signatures, overflow-safe i64 — add(a,b)
3. Celsius to Fahrenheit — f64, numeric casting with `as` — convert both ways
4. Even or Odd — bool, % operator, if expressions — is_even(n)
5. Max of Three — if as expression, std::cmp::max — max3(a,b,c)
6. FizzBuzz — match on tuples, String building — fizzbuzz(n) -> String for one number, and fizzbuzz_list(n) -> Vec<String>
7. Factorial — loops (for, ranges), u64, checked_mul returning Option — factorial(n) -> Option<u64>
8. Sum a Slice — slices &[i32], iter().sum() — sum(nums)
9. Count Vowels — chars(), iterator filter/count — count_vowels(s)
10. Reverse a String — chars().rev().collect() — reverse(s)
11. Palindrome Check — string normalization, to_lowercase, filter alphanumeric — is_palindrome(s)
12. Largest Element — Option<T>, iter().max(), copied() — largest(&[i32]) -> Option<i32>
13. Letter Grade — match with ranges and guards — grade(score: u32) -> char
14. Fibonacci — mutable variables, loops, tuple assignment — fib(n) -> u64
15. Word Count — split_whitespace, count — word_count(s)
16. Swap and Destructure — tuples, destructuring, returning tuples — swap((a,b)), min_max(&[i32]) -> Option<(i32,i32)>
17. Square Everything — map + collect into Vec — squares(&[i32]) -> Vec<i32>
18. Keep the Evens — filter, closures, into_iter vs iter — evens(Vec<i32>) -> Vec<i32>
19. Rectangle Struct — structs, impl blocks, methods, associated fn new — area, perimeter, is_square, can_hold
20. Compass Directions — enums, match exhaustiveness, impl on enums — turn_left/turn_right/opposite
21. Safe Division — Option, None vs Some — safe_div(a,b) -> Option<i32>
22. Parse an Integer — Result, str::parse, map_err — parse_age(&str) -> Result<u8, String>
23. Capitalize Words — String building, char::to_uppercase, split — capitalize(s)
24. Rotate an Array — arrays [T; N], indexing, rotate_left — rotate(arr, k)
25. Contains Duplicate — HashSet, insert returns bool — has_duplicate(&[i32])
26. Character Frequency — HashMap, entry().or_insert — char_freq(s) -> HashMap<char, usize>
27. Two Sum — HashMap lookups, enumerate — two_sum(&[i32], target) -> Option<(usize,usize)>
28. Ownership Move — move semantics, taking & returning String — shout(s: String) -> String, plus a fn taking &String vs String
29. Borrow the Longest Word — borrowing, &str returns, lifetime elision — longest_word(s) -> &str
30. Mutable References — &mut Vec, push, in-place modification — append_squares(&mut Vec<i32>), double_all(&mut [i32])
31. Remove Duplicates — sort, dedup, retain — unique_sorted(Vec<i32>) -> Vec<i32>, remove_negatives(&mut Vec<i32>)
32. Temperature Stats — returning tuples / structs, f64 aggregation — stats(&[f64]) -> Option<(f64,f64,f64)>
33. Binary Representation — format! specifiers {:b} {:x} {:08b}, u32::from_str_radix — to_binary, from_binary
34. Sum of Digits — integer arithmetic, while loops, % and / — digit_sum(u64), digital_root
35. Leap Year — boolean logic, && || — is_leap(year), days_in_month(year, month) -> Option<u32>

## Medium (36-75)
36. Shapes with Traits — traits, trait objects Vec<Box<dyn Shape>>, dynamic dispatch — total_area
37. Generic Largest — generics, trait bounds T: PartialOrd + Copy — largest<T>
38. Display a Point — impl fmt::Display, Debug derive, to_string — Point and Line display
39. Custom Errors and ? — custom error enum, ? operator, impl Display for error — parse "x,y" into Point
40. Generic Stack — generic struct Stack<T>, Vec, Option returns — push/pop/peek/len/is_empty
41. Ticket Queue — VecDeque, push_back/pop_front — process tickets round-robin
42. Valid Parentheses — stack with Vec<char>, match — is_valid("([]{})")
43. Group Anagrams — HashMap<String, Vec<String>>, sorting chars, sort output — group_anagrams
44. Top K Words — HashMap counting, sort_by with tie-breaks, Ordering::then — top_k(text,k)
45. Run-Length Encoding — Peekable iterators, String building — encode("aaabcc") -> "3a1b2c"
46. Run-Length Decoding — char::to_digit, parsing multi-digit counts, Result — decode
47. Caesar Cipher — char/u8 arithmetic, is_ascii_alphabetic, modular arithmetic — encrypt/decrypt
48. Roman to Integer — HashMap or match, windows / lookahead — roman_to_int
49. Integer to Roman — const arrays of tuples, greedy loops — int_to_roman
50. Matrix Transpose — Vec<Vec<T>>, nested iteration, generics with Clone — transpose
51. Binary Search — slices, usize indices, Ordering, cmp — binary_search(&[i32], target) -> Option<usize> (implement manually)
52. Merge Sorted Vectors — two pointers, Vec::with_capacity, extend_from_slice — merge
53. Insertion Sort In Place — &mut [T], swap, generics T: Ord — insertion_sort
54. Fibonacci Iterator — implementing Iterator trait, next(), take/skip adaptors — struct Fib
55. Closure Factories — closures, impl Fn return types, move — make_adder, make_multiplier, compose
56. Apply N Times — generic F: Fn(T)->T, higher-order functions — apply_n
57. Stateful Counter Closures — FnMut, captured mutable state — make_counter, call a FnMut k times
58. Text Highlighter with Lifetimes — struct holding &'a str, explicit lifetimes — Excerpt { text: &'a str } with first_sentence, words
59. Bank Account — methods with &mut self, Result errors enum — deposit/withdraw/transfer
60. Inventory Manager — HashMap<String, u32> inside struct, entry API, Option — add/remove/stock
61. Conversions with From — From/Into traits — Celsius/Fahrenheit newtypes, From<(u8,u8,u8)> for Rgb
62. Validated Types with TryFrom — TryFrom, newtype pattern — EvenNumber, Percentage
63. Vector Math Operators — std::ops Add, Sub, Mul, Neg, derive PartialEq — Vec2
64. Sorting Structs — derive PartialEq Eq PartialOrd Ord, sort_by_key, sort_by with cmp chains — sort employees
65. Singly Linked List — Option<Box<Node>>, take(), recursion — push/pop/reverse/to_vec
66. Binary Search Tree — Box, Option, recursive insert/contains/inorder — BST of i32
67. Spiral Matrix — 2D traversal, boundaries — spiral_order
68. Longest Unique Substring — sliding window, HashMap<char, usize> — length_of_longest_substring
69. Count Islands — grid DFS, &mut Vec<Vec<char>>, recursion/explicit stack — num_islands
70. Shortest Path in Grid — BFS with VecDeque, visited set — shortest_path(grid, start, end) -> Option<usize>
71. Prime Sieve — Vec<bool>, step_by, iter().enumerate().filter_map — primes_up_to
72. GCD and LCM — recursion, u64, checked arithmetic, fold over slices — gcd, lcm, gcd_of
73. Unicode-Aware Strings — chars vs bytes, char_indices, len() vs chars().count() — char_len, truncate_chars, reverse_words
74. Config Parser — split_once, trim, lines(), HashMap, Result with line numbers — parse_config
75. Iterator Chains — zip, enumerate, fold, windows, chunks — dot product, pairwise diffs, chunk sums

## Hard (76-100)
76. LRU Cache — HashMap + VecDeque (or ordering index), struct invariants — get/put with capacity
77. Shared Ownership with Rc<RefCell> — Rc, RefCell, borrow_mut, Rc::strong_count — shared bank ledger / graph nodes
78. Tree with Parent Links — Weak pointers, Rc<RefCell<Node>>, upgrade() — depth / path to root
79. Expression Evaluator — tokenizer enum, recursive descent parsing, precedence, Result errors — eval("2*(3+4)")
80. Associated Types — trait with associated type, generic over containers — Container trait / custom Iterator-like trait
81. Dijkstra's Shortest Path — BinaryHeap, std::cmp::Reverse, adjacency lists — dijkstra
82. Topological Sort — Kahn's algorithm, HashMap<_, Vec<_>>, cycle detection Result — task ordering
83. Union-Find — path compression, union by rank, Vec<usize> — count components, connected
84. Trie — HashMap<char, Box<Node>> or [Option<Box>; 26], recursion — insert/search/starts_with/words_with_prefix
85. Parallel Sum with Threads — std::thread::spawn, move closures, JoinHandle, chunks — parallel_sum
86. Shared Counter with Arc<Mutex> — Arc, Mutex, lock(), thread scope — concurrent word counting
87. Channel Pipeline — std::sync::mpsc, multiple producers, iterating receiver — pipeline that squares numbers from several workers
88. Generic Matrix — generic struct with trait bounds (Add + Mul + Copy + Default), impl Mul for Matrix, Result on shape mismatch
89. Vending Machine State Machine — enums with data, consuming self transitions — insert coin/select/dispense
90. Builder Pattern — ownership-taking builder methods (self -> Self), Option fields, validation Result — HttpRequest builder
91. Custom Split Iterator — struct with lifetime implementing Iterator<Item = &'a str> — split on a delimiter manually
92. Edit Distance — 2D dynamic programming, Vec<Vec<usize>>, chars as Vec — levenshtein
93. Longest Increasing Subsequence — O(n log n), partition_point / binary_search — lis_length
94. N-Queens — backtracking, recursion, Vec<bool> state — count solutions, first solution as board strings
95. Sudoku Solver — backtracking, [[u8; 9]; 9], mutable recursion — solve(&mut board) -> bool
96. 0/1 Knapsack — DP table, 1D rolling array, items as tuples — max value
97. Big Integer Strings — Vec<u8> digits, carry propagation — add_strings, multiply_strings
98. Mini JSON Parser — recursive enums (Value), Peekable<Chars>, Result errors, Box/Vec/HashMap — parse null/bool/number/string/array/object
99. Event Bus — Box<dyn Fn(&Event)>, HashMap<String, Vec<...>>, closures capturing Rc<RefCell<>> — subscribe/emit
100. Custom Smart Pointer — Deref, DerefMut, Drop, Rc<Cell<usize>> drop counter — MyBox<T> and a guard that logs on drop

## Axum track (101-120) — track "axum", local runner only (axum 0.8, tokio, tower, serde, serde_json)
Every problem exposes `pub fn app() -> Router` (or `pub fn app(state) -> Router` when noted) and is tested with `app().oneshot(request)`.

### Easy (101-107)
101. Hello, Axum — Router, handlers, route + get — GET / and /about return text
102. Path Parameters — Path<T> extractor, tuple paths, `{id}` syntax, typed parsing (400 on bad u32) — /users/{id}, /add/{a}/{b}
103. Query Parameters — Query<T>, serde Deserialize, Option fields and #[serde(default)] — /greet?name=&excited=
104. Status Codes and Fallback — StatusCode, (StatusCode, body) tuples as IntoResponse, Router::fallback — /teapot 418, /created 201, custom 404 text
105. JSON Responses — Json<T>, #[derive(Serialize)], serde rename — GET /health {"status":"ok","uptime_checks":..}, GET /items list
106. JSON Request Bodies — Json extractor, #[derive(Deserialize)], POST handlers — POST /sum {"numbers":[..]} -> {"sum":..,"count":..}
107. Method Routing — get().post().delete() chaining on one path, 405 behavior, any() — /resource

### Medium (108-114)
108. Shared State — State<T>, Router::with_state, Arc<AtomicU64> counter, Clone state — /visit increments, /count reads
109. In-Memory Todo API — Arc<Mutex<HashMap>>, Path + Json together, 201/404/204 — CRUD /todos
110. Custom Error Type — enum AppError implementing IntoResponse, Result<Json<T>, AppError>, ? in handlers, JSON error body {"error":..}
111. Headers In and Out — HeaderMap extractor, reading User-Agent / X-Api-Key, setting response headers via ([(HeaderName, value)], body) — /whoami, /secure
112. Nested and Merged Routers — Router::nest, Router::merge, modular route fns — /api/v1/users, /api/v1/posts, /health
113. Request Validation — handling JsonRejection (Result<Json<T>, JsonRejection>), validation rules, 422 with field errors JSON — POST /signup
114. Pagination and Filtering — Query with defaults, filtering + sorting + paging a Vec in State, response meta {page, per_page, total, items}

### Hard (115-120)
115. Custom Extractor — impl FromRequestParts for AuthUser (Bearer token lookup), custom rejection 401 JSON — /me, /admin (403 for non-admin)
116. Middleware with from_fn — axum::middleware::from_fn, Next, adding x-request-id / x-response-time headers, short-circuit auth guard on a route_layer
117. Rate Limiter Middleware — middleware::from_fn_with_state, per-API-key counters in Arc<Mutex<HashMap>>, 429 with retry info, limits configurable via app(limit)
118. URL Shortener — POST /shorten (201 + code, idempotent per URL), GET /{code} Redirect (307/308) with Location header, GET /stats/{code} hit counter, validation
119. Background Jobs — tokio::spawn worker + tokio::sync::mpsc, POST /jobs returns 202 + id, GET /jobs/{id} status pending/done with result; tests poll briefly with tokio::time::sleep (bounded, < 2s)
120. Mini Bank API (capstone) — State with RwLock, accounts + atomic transfers, AppError -> status mapping (404/409/422), JSON everywhere, idempotent transfer ids
