from FunctionBase import Function, Term, FunctionBase, Argument
from counting import my_count
#from trace import tracef, tracev, tracer
from verbose import get_verbose

class QueryDepthError(Exception):
	pass

def remove_duplicates(list) -> list:
	"""Remove duplicates from a list."""
	rlist = []
	# for a in list:
	# 	if a not in rlist:
	# 		rlist.append(a)
	[rlist.append(x) for x in list if x not in rlist]
	return rlist


def merge_tuples_difference(merge_map, tuple0, tuple1):
	"""Return tuple subset representing the difference between tuple0 and tuple1 """
	#tracef(f"merge_tuples_difference: {tuple0}, {tuple1}, {merge_map}")

	new_tuple = tuple1.copy()
	all_matched = True
	for ax, a in enumerate(tuple1):
		my_count.tuples_compared()
		if merge_map[ax] is None:
			continue
		elif a != tuple0[merge_map[ax]]:
			all_matched = False
			break
	if all_matched:
		new_tuple = []

	#tracer(f"merge_tuples_difference: {new_tuple}")
	return new_tuple


def merge_tuples_join(merge_map, tuple0, tuple1):
	"""Return join tuples = tuple0 args that match tuple1, plus tuple1_only args if other args match."""
	#tracef(f"merge_tuples_join: {tuple0}, {tuple1}, {merge_map}")

	new_tuple = tuple0.copy()
	for ax, a in enumerate(tuple1):
		my_count.tuples_compared()
		if merge_map[ax] is None:
			new_tuple = new_tuple + [a]
		elif a != tuple0[merge_map[ax]]:
			new_tuple = []
			break

	#tracer(f"merge_tuples_join: {new_tuple}")
	return new_tuple


def join_multi_inference(conditions, results):
	"""Logical join of results from multiple conditions to one"""
	#tracef("join_multi_inference:")
	#tracev(f"conditions= {conditions}results= {results}")

	# We can asssume all positive conditions are bunched at right and all negations similarly so at left. Join all
	# positive conditions together first, then apply negative conditions to eliminate un-wanted tuples.

	if len(results) > 2:
		(status, results[1]) = join_multi_inference(conditions[1:], results[1:])

	# Select the merge function to use. join for two positive conditions, difference otherwise.
	if not conditions[0].term.negation and not conditions[1].term.negation:
		new_results = []
		for tuple0 in results[0]:
			for tuple1 in results[1]:
				new_tuple = merge_tuples_join(conditions[1].merge_map, tuple0, tuple1)
				if new_tuple:
					new_results.append(new_tuple)
	else:
		new_results = results[1].copy()
		for tuple1 in results[1]:
			for tuple0 in results[0]:
				if not merge_tuples_difference(conditions[1].merge_map, tuple0, tuple1):
					new_results.remove(tuple1)

	if new_results:
		status = True
	else:
		status = False

	my_count.inferences_joined()
	#tracer(f"join_multi_inference: {status}, {new_results}")
	return (status, new_results)


def resolve_multi_inference(func, results):
	"""Resolve a multi-inferece into a single-condition inference with a consolidated result."""
	#tracef(f"resolve_multi_inference: {func}")
	#tracev(f"results: {results}")

	if len(func.conditions) < 2:
		print("Should not happen: resolve_multi_inference called with one or no condition.")
		return (False, results)

	elif len(results) == 1:
		print("Should not happen: resolve_multi_inference called with one result set!")
		return (False, results)

	(status, results) = join_multi_inference(func.conditions, results)

	#tracer(f"resolve_multi_inference: {status}, {results}")
	return (status, [results])


def resolve_inference(func, status, results):
	"""Resolve inference arguments by selecting arg values from the results according to from_argmap."""
	#tracef(f"resolve_inference: {func}, {status}, {results}")

	if func.is_multi_inference:
		(status, results) = resolve_multi_inference(func, results)

	if len(results) > 1:
		print("resolve_inference: Should not happen - called with multi-inference results.")
		raise UserWarning

	new_results = []
	for condition in results:
		new_results = []
		for tuple in condition:
			new_tuple = []
			for ax, arg in enumerate(func.term.arguments):
				if func.conditions[0].from_arg_map[ax] is not None:
					new_tuple.append(tuple[func.conditions[0].from_arg_map[ax]])
			new_results.append(new_tuple)

	results = new_results

	#tracer(f"resolve_inference: {status}, {results}")
	return (status, results)


def bind_result_values(result_tuple, arg_map, term) -> Term:
	"""Return a list of arguments for the term based on the result-tuple."""
	#tracef(f"bind_result_values: {result_tuple}, {arg_map}, {term}")
	new_args = []
	for ax, arg in enumerate(term.arguments):
		if arg_map[ax] is not None:
			new_args.append(Argument(result_tuple[arg_map[ax]]))
		else:
			new_args.append(term.arguments[ax])
	#tracer(f"bind_result_values: {new_args}")
	return Term(name = term.name, arguments = new_args)


def bind_goal_values(goal, arg_map, term) -> Function:
	"""Return a new goal substituting goal values into the term."""
	#tracef(f"bind_goal_values: {goal}, {arg_map}, {term}")
	new_args = []
	for ax, arg in enumerate(term.arguments):
		# if arg is in the goal, use thegoal value. otherwise pass it along
		if arg_map[ax] is not None and arg_map[ax] <= len(goal.term.arguments)-1:
			new_args.append(goal.term.arguments[arg_map[ax]])
		else:
			new_args.append(term.arguments[ax])

	new_goal = Function(Term(name=term.name, arguments=new_args))

	#tracer(f"bind_goal_values: {new_args}")
	return new_goal


def eval_action(func, function_base):
	#tracef(f"eval_action: {func}")

	results = []
	status = True
	fbase = FunctionBase(facts=function_base.facts, inferences=function_base.inferences)
	for condition in func.conditions:
		(cstatus, qr) = _query(Function(condition.term), fbase)
		status = status and cstatus  # all conditions must be true for the action to be true.
		results.append(qr)
	(status, results) = resolve_inference(func, status, results)

	#tracer(f"eval_action: {status}, {func.term} = {results}")
	return (status, results)


def eval_inference(func, goal, function_base):
	"""Return a ValPair results list for all conditions in a function."""
	#tracef(f"eval_inference: {func.term}")

	results = []
	status = True
	for condition in func.conditions:
		new_goal = bind_goal_values(goal, condition.to_arg_map, condition.term)  # Pass goal values to condition
		fbase = function_base
		if new_goal.term.name == func.term.name:  		# go facts_only on self-reference
			fbase = FunctionBase(facts=function_base.facts)

		(cstatus, qr) = _query(new_goal, fbase)

		if func.is_negation:
			cstatus = not cstatus
		status = status and cstatus		# all conditions must be true for the funcitno to be true.
		results.append(qr)

	(status, results) = resolve_inference(func, status, results)

	#tracer(f"eval_inference{status}, {func.term} = {results}")
	return (status, results)


def eval_fact(goal, func):
	"""Results for facts are the fact arguments values. Generate results from them."""
	#tracef(f"eval_fact: {goal}, {func}")

	results = []
	for f, arg in enumerate(func.term.arguments):
		results.append(arg)
	results = [results]
	status = any(results)

	#tracer(f"eval_fact: {status}, ", results)
	return (status, results)


def eval_functions(goal, function_list, function_base):
	"""Return a list of results for each function."""
	#tracef(f"eval_functions: {goal.term}: {function_list}")

	results = []
	status = False
	for f, func in enumerate(function_list):
		if func.is_inference:
			(cstatus, cresults) = eval_inference(func, goal, function_base)
		else:
			(cstatus, cresults) = eval_fact(goal, func)
		status = cstatus or status
		if cresults:
			results.extend(cresults)

	if goal.is_negation:
		status = not status

	#tracer(f"eval_functions: {status}, {goal.term} = {results}")
	return (status, results)


MAX_QUERY_DEPTH		= 10
query_depth				= 0
deepest_query 			= 0

def get_query_depth():
	return query_depth


def _query(goal, function_base):
	"""Return query results for goal. Internal entry point for solve and recursive calls"""
	global query_depth, deepest_query
	#tracef(f"query: {goal.term}")

	query_depth += 1
	if query_depth > deepest_query:
		deepest_query = query_depth

	if query_depth > MAX_QUERY_DEPTH:
		query_depth -= 1
		print(f"Query depth exceeded solving: {goal.term}")
		raise	QueryDepthError

	funcs = function_base.find(goal)
	(status, results) = eval_functions(goal, funcs, function_base)
	results = remove_duplicates(results)

	query_depth -= 1
	#tracer(f"query: {status}, {results}")
	return (status, results)

def query(goal, function_base):
	"""Return query results for goal. Selects facts and inferences only, excluding actions."""

	try:
		result = _query(goal, function_base)
	except QueryDepthError:
		return (False, [])
	else:
		if get_verbose():
			print(f"Max query depth = {deepest_query}")

	return result
