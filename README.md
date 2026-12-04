# Project 3: Tic Tac Toe

**Author:** _John_Lee_

**GitHub username:** junsung0501

**Agent name for the tournament:** OpenTwos



### Getting started

You will write a Tic Tac Toe board, an agent that plays it by searching ahead, and a tournament that plays agents against each other. Run everything from this top folder:

```bash
cargo run -- human random                   # play against a random agent, 3x3
cargo run -- human minimax                  # play against your agent, once it exists
cargo run -- minimax greedy --board walls   # your agent against Greedy, 5x5 with walls
cargo run -- tournament --board walls       # everyone against everyone
cargo run --bin arena                       # your heuristics against each other
cargo run -- --help                         # the full list of options
```

Until you write the board, every one of these stops with `not yet implemented`.

### The files

```
src/board.rs        checkpoint 1. The board: moves, apply and undo, score, game over
src/minimax.rs      checkpoint 2, then 3. Your agent
src/tournament.rs   checkpoint 3. The round robin
tests/my_tests.rs   checkpoint 1. Your tests of the board
src/bin/arena.rs    checkpoint 3. A playground for pitting heuristics against each other

src/agent.rs        the Agent trait, and FirstMove, Random, Greedy, and Human
src/game.rs         plays one game between two agents, with a clock
src/layout.rs       starting boards: bigger, with or without walls
src/player.rs       X and O
src/main.rs         the command line
tests/cp1.rs, cp2.rs, cp3.rs   the checkpoint tests
```

**Change only those five files**, plus the writeup at the bottom of this one. Your agent has to compile against our copy of everything else when it enters the tournament, so anything you change outside `minimax.rs` won't come with it. The arena is a scratch pad and isn't graded.


### Running your tests

There is one test file per checkpoint, plus your own. Run them from this top folder:

```bash
cargo test --test cp1        # the board
cargo test --test my_tests   # your tests of the board
cargo test --test cp2        # Minimax on 3x3
cargo test --test cp3        # 5x5, the heuristic, and the round robin
cargo test                   # all of them
```

Add part of a test's name to run just the matching ones: `cargo test --test cp1 undo`.

**If a test hangs**, your search is looking too far ahead. Full minimax on a 5x5 board never finishes, which is what checkpoint 3's depth limit is for. Press Ctrl-C and run the one test on its own.

## Your writeup

Answer the questions from the project handout here, under the headings below. Leave the headings where they are, and leave everything above this line alone. Answers should be about 2-3 sentences per question unless the handout says otherwise.

**Write the answers yourself.** AI can help you understand a question, but the words here have to be yours. The AI citation at the end is required: what you used, for what, and how. If you used none, say so.

### 1. Clone or undo

In 'search', I applied the move and undid it by making a move on the board with 'apply_move', then I looked at the result, and then I took the move back with 'undo', so I kept using the same board the whole time. If I copied the whole board before every move, there would be way more memory, which means there will be hundreds of thousands of copies. The cost for cloning is that it will take much more time than changing and un-changing one square.

### 2. One trait, many agents

With the 'kind' enum design, adding a classmate's agent will be easier with all the agents sitting in one file and Rust will ensure that match covers every kind. However, it would also be harder because it will require to edit the shared 'kind' enum and the big 'match' inside 'choose_move'. It will cause everyone's code to end up in one file. With our trait, a new agent will have its own 'impl Agent for' block. 

### 3. Why `Vec<Box<dyn Agent>>`

`Vec<Agent>` doesn't compile because 'Agent' is a trait, which means there is no real type for the 'Vec' to hold. `Vec<dyn Agent>` also fails because 'dyn Agent' is unsized, so that the compiler can't know its size. A 'Box' a fixed-size pointer to the agent on the heap, so `Vec<Box<dyn Agent>>` can hold all our different agents.

### 4. How big is the tree

| Board | Depth | Leaves | Slowest move |
| --- | ---: | ---: | ---: |
| 5x5 | 2 | 600 | 0.001 s |
| 5x5 | 3 | 13,800 | 0.015 s |
| 5x5 | 4 | 303,600 | 0.315 s |
| 7x7 | 2 | 2,352 | 0.006 s |
| 7x7 | 3 | 110,544 | 0.210 s |
| 7x7 | 4 | 5,085,024 | 9.595 s |

I used the formula, n² × (n²−1) × … × (n²−d+1) to calculate the number of leaves. For example, as the table moves from 5x5 to 7x7 at depth 4, it gives about 17 times more leaves at 7x7 compared to 5x5. Each leaf splits into about n² − (d − 1) every time the depth goes up by one, so the times in my table has also increased. If the heuristic looks at every cell in every direction, each leaf costs about n² work, so one move is about n^(2d) × n², which is O(n^(2d+2)) in big-O term.

### 5. Your heuristic

My heuristic gives 2 points for a finished run and 1 point for an 'open two' (two marks in a line with an empty third cell) while O's are counting against X. I added the 'open twos' because 'score()' can't see a threat until it is finished.

```
  #  Name                 Points  Wins  Draws  Losses 
  1  mine(depth 4)           137    45      2       1
  2  mine(depth 2)           106    34      4      10
  3  score only(depth 4)      56    15     11      22
  4  score only(depth 2)      40    11      7      30
  5  Greedy                    7     1      4      43
```
In the standings, 'mine' beat 'score only' by 66 points at depth 2 and 81 at depth 4, and 'mine' gained 31 points while 'score only' gained 16 from depth 2 to 4. What surprised me was that my heuristic at depth 2 had more points than 'score-only' at depth 4, even though depth 4 looks two moves further ahead. With these results, I assume that the heuristic mattered more than the depth. 

### 6. Process

I used the original 'my_heuristic' and it returned 'board.score()', but 4 of the 11 Checkpoint 3 tests failed. I realized that it failed because 'score()' only counts runs of three that are already finished. In my commit at Checkpoint 3, I later changed 'my_heuristic' to give 2 points per finished run and 1 point per 'open two', with O's counting against X, and then all 11 tests passed. If I could change anything next time, I would use HashMap to remember boards my 'search' already scored.


### AI citation

I used Claude as an assistant to help me understand the project and the writeup questions. It helped me to understand and write the codes such as the 'minimax search', 'round_robin', and 'my heuristic'. Also for the writeup, it helped me to understand the questions.
