from dataclasses import dataclass, field, InitVar
from random import randrange
from FunctionBase import Term, Function, FunctionBase, ResultTuple, Symbols, FunctionList
from counting import my_count
from query import _query, bind_result_values, eval_action, QueryDepthError
#from #trace import #tracef, #tracer
from verbose import get_verbose


@dataclass
class ActionTuple:
   """ActionTuple(function, [values], [assert_list]) -- Func/value tuples and corresponding assert list."""
   func: Function       = field(default_factory=Function)
   values: list         = field(default_factory=list)
   assert_list: list    = field(default_factory=list)

   def __str__(self):
      return f"{Symbols[self.func.term.name]}(" + \
             f"), {Symbols[self.func.term.name]}(".join(
                [", ".join(
                   [f"{Symbols[tx[x]]}" for x, r in enumerate(tx)]
                ) for tx in self.values]
             ) + ")"

   def is_empty(self):
      return len(self.values) == 0

   def spin_the_wheel(self):
      """Pick a tuple, any tuple."""
      if len(self.values) > 1:
         return randrange(len(self.values) - 1)
      elif self.values:
         return 0
      else:
         return None

   def generate_assert_list(self, values):
      """Returns a Term ready to be asserted, with completed argument values."""
      #tracef(f"action_tuple.generate_assert_list: {values}")
      assert_list = []
      for assertion in self.func.assertions:
         new_assertion = bind_result_values(values, assertion.to_arg_map, assertion.term)
         assert_list.append(new_assertion)
      #tracer(f"action_tuple.generate_assert_list: {assert_list}")
      return assert_list

   def get_next(self):
      """Return an action tuple in the form with resolved assert_list."""
      #tracef(f"action.tuple.get_next:")
      tx = self.spin_the_wheel()
      if tx is None:
         assert_list = []
      else:
         assert_list = self.generate_assert_list(self.values[tx])
      action_tuple = ActionTuple(self.func, [self.values[tx]], assert_list)
      self.values.pop(tx)
      #tracer(f"action_tuple.get_next: " + ", ".join([f"{t}" for t in assert_list]))
      return action_tuple


@dataclass
class ActionQueue:
   """ActionQueue(action_queue) -- unordered list of ActionTuples."""
   action_queue: [ActionTuple]
   MAX_ACTION_QUEUE = 10

   def __init__(self):
      self.action_queue = []

   def __str__(self):
      return ", ".join([f"{q}" for q in self.action_queue])

   def is_empty(self):
      return len(self.action_queue) == 0

   def add(self, func, values):
      """Add an entry to the ActionQeueue."""
      #tracef(f"ActionQueue.add: {func}")
      if len(self.action_queue) >= self.MAX_ACTION_QUEUE:
         print("Exceeded MAX_ACTION_QUEUE. Add ignored.")
         return
      action_tuple = ActionTuple(func, values, [])
      self.action_queue.append(action_tuple)
      #tracer(f"ActionQueue.add: {func}")
      return

   def spin_the_wheel(self):
      """Select an ActionQueue entry."""
      #tracef("action_queue.spin_the_wheel")
      if len(self.action_queue) > 1:
         #tracer("action_queue.spin_the_wheel")
         return randrange(len(self.action_queue) - 1)
      elif self.action_queue:
         #tracer("action_queue.spin_the_wheel")
         return 0
      else:
         #tracer("action_queue.spin_the_wheel")
         return None

   def get_next(self) -> ActionTuple:
      """ActionQueue: Return ac ActionTuple with the selected action and a corresponding assert_list."""
      #tracef(f"action_queue.get_next:")
      tx = self.spin_the_wheel()
      if tx is None:
         action_tuple = ActionTuple(Function(Term(0,[])))
      else:
         action_tuple = self.action_queue[tx].get_next()
         if self.action_queue[tx].is_empty():
            self.action_queue.pop(tx)
      #tracer(f"action_queue.get_next: {action_tuple}")
      return action_tuple


@dataclass
class SolveNode:
   history: []
   cost: int
   parent: []
   function_base: InitVar[FunctionBase]
   id: int = field(init=False)
   facts: FunctionList = field(init=False)
   hashes: set = field(init=False)
   queue: ActionQueue = field(init=False)
   id_counter = 0

   def __post_init__(self, function_base):
      self.id = SolveNode.id_counter
      SolveNode.id_counter += 1
      self.facts = function_base.facts
      self.queue = ActionQueue()
      for func in function_base.actions:
         (status, values) = eval_action(func, function_base)
         if status and values:
            self.queue.add(func, values)

      self.hashes = set()
      for fact in self.facts:
         self.hashes.add(fact.term)

      my_count.nodes_created()
      if get_verbose():
         print(f"New node{self}")

   def __str__(self):
      return f"[{self.id}]: cost={self.cost}, actQ= {self.queue}, hist= {self.history}"

   def get_history(self):
      """Return the node's history."""
      if self.parent:
         p = self.parent.get_history()
         p.append(self.history)
         return p
      else:
         return []

   def is_depleted(self):
      """Returns true if the node has no more possible actions remaining."""
      return self.queue.is_empty()

   def feeling_lucky(self):
      """-----------------------------------------------> Decide when to switch to a different node. """
      # currently, stay at the current node until we've exhausted all it's actions
      return not self.is_depleted()

   def poke(self) -> ActionTuple:
      """Pokes the node for the next action."""
      #tracef("node.poke:")
      if get_verbose():
         print(f"Poke node{self}")
      action_tuple = self.queue.get_next()
      #tracer("node.poke:")
      return action_tuple

   def apply_asserts(self, assert_list):
      new_facts = FunctionList(self.facts)
      for term in assert_list:
         if term.negation:
            try:
               new_facts.remove(Function(Term(abs(term.name), term.arguments)))  # allow remove facts that are not there.
            except ValueError:
               pass
         else:
            new_facts.append(Function(term))
      return new_facts

   def apply_action(self, action_tuple, function_base, node_collection):
      """Apply the action to generate a new state in a new node."""
      #tracef("node.apply_action:")
      if get_verbose():
         print(f"Apply action = {action_tuple}")
      new_facts = self.apply_asserts(action_tuple.assert_list)
      new_history = ResultTuple(action_tuple.func, action_tuple.values[0])  # we need just a single tuple, so just pick it out.
      new_fbase = FunctionBase(new_facts, function_base.inferences, function_base.actions)
      new_node = SolveNode(parent=self, history=new_history, cost=self.cost + 1, function_base=new_fbase)
      node_collection.add(new_node)
      #tracer("node.apply_action:")
      return new_node


MAX_SOLVE_ITERATIONS = 10000


def solve(goal, function_base):
   """Solve <goal>, returning query results for <goal> and the history of actions taken to the solution."""
   #tracef(f"solve: {goal.term}")

   # ------------------------------------------------------------
   # Select a solve strategy here ...
   # ------------------------------------------------------------
   node_collection = IterativeWidthStrategy()

   # initialize
   solve_iterations = 0
   history = []
   results = []
   status = False
   SolveNode.id_counter = 0
   current_node = SolveNode(parent=[], history=[], cost=0, function_base=function_base)
   new_node = current_node
   node_collection.add(new_node)

   # Query the initial state
   fbase = FunctionBase(current_node.facts, function_base.inferences)
   try:
      (status, results) = _query(goal, fbase)
   except QueryDepthError:
      #tracer(f"solve: {status}, {results}")
      return ((status, results), history)

   # loop until resolving nodes until we get a solution
   while not status and not results and solve_iterations < MAX_SOLVE_ITERATIONS:

      # pick a node to work with
      current_node = node_collection.spin_the_wheel(current_node)

      # If there are no new nodes to try, start over at the top.
      if current_node is None:
         current_node = SolveNode(parent=[], history=[], cost=0, function_base=function_base)
         node_collection.add(current_node)

      # poke it to get the next action to try
      action_tuple = current_node.poke()
      if not action_tuple.assert_list:
         print("I tried everything but nothing worked. I give up ...")
         break
      try:
         new_node = current_node.apply_action(action_tuple, function_base, node_collection)
      except ValueError as tag:
         print("\n", tag)
         return ((status, results), history)

      # Ok, query again to see if we got it ...
      fbase = FunctionBase(new_node.facts, function_base.inferences)
      try:
         (status, results) = _query(goal, fbase)
      except QueryDepthError:
         #tracer(f"solve: {status}, {results}, {history}")
         return ((status, results), history)

      my_count.solve_iterations()
      solve_iterations += 1

   # Did we just exhaust ourselves?
   if solve_iterations >= MAX_SOLVE_ITERATIONS:
      print("Max Solve Iterations Exceeded.")

   # Either way, get our progress and return.
   history = new_node.get_history()

   #tracer(f"solve: {status}, {results}, {history}")
   return ((status, results), history)


# ----------------------------------------------------------------------------------
# Solve Strategies
#
# Select a solve strategy from the ones below ... and invoke it above.
#
# ----------------------------------------------------------------------------------

@dataclass
class RandomSelectStrategy:
   """Explores all children before randomly selecting a node to jump to next."""

   def __init__(self):
      self.node_list = []

   def __str__(self):
      return "\n".join(f"{n}" for n in self.node_list)

   def add(self, node):
      self.node_list.append(node)

   def spin_the_wheel(self, current_node):
      #tracef(f"node_collection.spin_the_wheel: {current_node}")

      if not current_node.is_depleted():
         #tracer(f"node_collection.spin_the_wheel: {current_node}")
         return current_node

      n = 0
      while len(self.node_list) > 0:
         if len(self.node_list) > 1:
            n = randrange(len(self.node_list) - 1)
         else:
            n = 0
         if self.node_list[n].is_depleted():
            if len(self.node_list) > 1:
               self.node_list.pop(n)
            else:
               break
         else:
            break

      if get_verbose():
         print(f"Selecting node[{self.node_list[n].id}]")

      #tracer(f"node_collection.spin_the_wheel: {current_node}")
      return self.node_list[n]


@dataclass
class BreadthFirstSearchStrategy:
   """Breadth first search."""

   def __init__(self):
      self.node_list = []

   def __str__(self):
      return "\n".join(f"{n}" for n in self.node_list)

   def add(self, node):
      self.node_list.append(node)

   def spin_the_wheel(self, current_node):
      #tracef(f"node_collection.spin_the_wheel: {current_node}")

      if not current_node.is_depleted():
         #tracer(f"node_collection.spin_the_wheel: {current_node}")
         return current_node

      self.node_list = self.node_list[1:]

      if not self.node_list:
         return current_node

      if get_verbose():
         print(f"Selecting node[{self.node_list[0].id}]")

      #tracer(f"node_collection.spin_the_wheel: {current_node}")
      return self.node_list[0]


"""
Iterative Width
"""


class IterativeWidthStrategy:
   """
	Returns nodes in breadth-first order, but only allows nodes with specific novelty
	Code assumes that node is just a list of true facts with no other structure
	"""

   def __init__(self):
      self.node_list = []

      # things which we've seen explicitly true at least once
      self.facts = set()

      # exactly the values of true and false we've seen for each fact
      self.atoms_seen = set()

      # (a,b) for an in self.facts_seen for b in self.facts_seen
      #   if a!=b
      self.pairs_seen = set()

      # set this to true after
      self.allow_novelty_2 = False

   def add(self, node):
      """ 
		Called upon first encountering a node
		"""
      # update set of possible atoms and pairs
      # check for new atoms
      for fact in node.hashes:
         if fact not in self.facts:
            self.facts.add(fact)

      # determine if node is novel
      node_is_novel = False
      # check if there is an atom that hasn't seen this truth value before
      for fact in self.facts:
         truth = (fact in node.hashes)
         if (fact, truth) not in self.atoms_seen:
            self.atoms_seen.add((fact, truth))
            node_is_novel = True

      # check if there is a pair of atoms that haven't seen this truth value before
      if self.allow_novelty_2:
         newpairs = [p for p in self.get_pairs(node) if p not in self.pairs_seen]
         for pair in newpairs:
            node_is_novel = True
            self.pairs_seen.add(pair)

      if get_verbose():
         print(f"Pairs seen = {len(self.pairs_seen)}")
         print(f"Node {node.id} is novel: {node_is_novel}")

      # add node to node list if novel
      if node_is_novel:
         self.node_list.append(node)

   def spin_the_wheel(self, current_node):
      """
		return the current node until depleted
		once depleted return the "oldest" non-depleted node.

		If all nodes are depleted, and we are in width 1, go to width 2
		"""
      if not current_node.is_depleted():
         return current_node

      self.node_list = self.node_list[1:]

      if not self.node_list:  # search failed
         if self.allow_novelty_2:  # search actually failed
            return current_node
         else:  # go to novelty 2
            self.allow_novelty_2 = True
            self.node_list = []
            self.facts = set()
            self.atoms_seen = set()
            self.pairs_seen = set()
            return None
      if get_verbose():
         print(f"Selecting node[{self.node_list[0].id}]")

      return self.node_list[0]

   def get_pairs(self, node):
      """
		return a list of all pairs of ATOMS in a node
		eg. (A: False, B:True) is a pair of atoms, even though A is not a fact in node
		"""
      # determine truth value of each atom in node
      return [((a, a in node.hashes), (b, b in node.hashes))
              for a in self.facts
              for b in self.facts
              if a < b]

   def __str__(self):
      return "\n".join(f"{n}" for n in self.node_list)

