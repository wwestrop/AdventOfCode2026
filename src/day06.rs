use std::collections::{HashMap, HashSet};

pub struct Edge<T> {
    from: T,
    to: Vec<T>,
}

pub fn day06(input: Vec<Edge<u16>>) -> u16 {
    let mut graph: HashMap<u16, HashSet<u16>> = HashMap::new();

    for edge_list in input {
        for edge in edge_list.to {
            add_edge(&mut graph, edge_list.from, edge);
            add_edge(&mut graph, edge, edge_list.from);
        }
    }

    let mut highest = 0;
    let mut highest_id = 0;
    for g in graph {
        if g.1.len() > highest {
            highest = g.1.len();
            highest_id = g.0
        }
    }

    return highest_id;
}

fn add_edge(graph: &mut HashMap<u16, HashSet<u16>>, vertex: u16, to: u16) {
    if !graph.contains_key(&vertex) {
        graph.insert(vertex, HashSet::<u16>::new());
    }

    graph.get_mut(&vertex).unwrap().insert(to);
}

pub fn parse_graph_edges(input: &str) -> Edge<u16> {
    let parts: Vec<&str> = input.split("-").collect();

    let vertex: u16 = parts[0].parse().unwrap();
    let raw_edges = parts[1];

    let edges: Vec<u16> = raw_edges.split(",")
        .map(|s| s.trim())
        .map(|s| s.parse().unwrap())
        .collect();

    return Edge {
        from: vertex,
        to: edges,
    }
}