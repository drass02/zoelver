/* use crate::factbase::{FactBase, FunctionList};

fn setup(*)

fn negation_normalize()
    invert all preconditoin negations
    add inverted asserts to all assertes -- watch for effect of inferences

Relax_normalize
    Remve all deasserts
    add condition vars to inference terms & actions

fn bind_values_to_conditions(function, qr)
    let bindings = vec![];
    for valtuple in qr {
        get_offset ... bind_goal_values_from(valtuple, function);
        let relevant_facts = vec![];
        for condition in function {
            apply offsets ... bind_goal_values_to(function, condition);
            relevant_facts.push()
        }
        bindings.push(relevant_facts);
    }
    bindings
}

fn heuristic_cost(addmax: fn(usize, usize)->usize, facts: FunctionList, inferences: FunctionList, actions: FunctionList) {
    negation_normalize();

 */
/*
    relax_normalize

    new node;
    node.facts = facts
    f0 = something
    while goal not in facts and costs_not_stabilized {
        //  action layer
        action_costs = !vec[]
        for all action in actions {
            if qr = eval_inference(action) {
                bindings = bind values to conditions (qr, action_function)
                for bound_action in bidings {
                    cost = calculate cost of action (bound_action)
                    action_costs.push( (bound_action, cost) )
                }
            }
        }
    }

    // todo: compute cost inferences

    // fact layer

    f_next = f_curr.clone();
    for (bound_action, action_cost) in action_costs {
        asserts = generate_asserts(boubd_action);
        for fact in asserts {
            cost = min(action_cost + 1, f_next.get(fact))
        }

        f_curr = f_next
    }
    for fact in goal {
        goal_cost = max/sum (goal_cost, f_curr.get_cost(fact))
    }
    goal_cost
    }

 */


