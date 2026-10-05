# zoelver
## A Classical Planner Implementation by Roberto Drassinower and Zoey Drassinower

The Zoelver project is the result of hobby investigation into the field of classical planning. Our goal was to understand the current popular planning algorithms, and re-implement them in Rust.
Problems can be specified in a custom specification language similar (but notably distinct) to PDDL. Like PDDL, it follows the STRIPS formalism with the addition of propositions and variables. Our language also supports "inferences" (equivalent to implication in formal logic). Modus ponens is automatically applied based on these, however modus tollens is not.

Zoelver consists of 3 major parts:
- the command-line interface
- the query engine
- the planning engine (aka solver)

#### Command Line Interface

#### Query Engine

#### Solver
The solver implements a  number of popular planning strategies:
- Naive breadth first search
- Iterative Width (non-serialized, so only compatible with single-fact goals)
    - IW is currently only supported up to width 2
- Lazy best-first heuristic search with h^add, h^max
- (todo) Best-first width-based search
(todo) Optionally, IW can be run before any of the complete algorithms

## Instructive Readings and Resources
The following resources were instrumental in developing our understanding of classical planning beyond simple naive search, and are highly recommended.

Novelty and Iterated Width: https://www.ijcai.org/proceedings/2021/0702.pdf
How to compute forward Heuristics (hAdd, hMax): https://cw.fel.cvut.cz/old/_media/courses/a4m36pah/07_relaxation.pdf
