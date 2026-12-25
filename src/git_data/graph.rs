use git2::{Oid, Repository};
use graphlay::{Direction, GraphBuilder, LayoutOptions, Size, layout as calculate_layout};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub(crate) struct CommitNode {
    pub(crate) id: Oid,
    pub(crate) parents: Vec<Oid>,
    pub(crate) message: String,
}

#[derive(Debug, Clone)]
pub(crate) struct GraphPoint {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct GraphNode {
    pub(crate) commit_id: Oid,
    pub(crate) message: String,
    pub(crate) x: f64,
    pub(crate) y: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct GraphEdge {
    pub(crate) from: Oid,
    pub(crate) to: Oid,
    pub(crate) points: Vec<GraphPoint>,
}

#[derive(Debug, Clone)]
pub(crate) struct CommitGraph {
    pub(crate) nodes: Vec<GraphNode>,
    pub(crate) edges: Vec<GraphEdge>,
}

pub fn walk_in_commits(repo: &Repository) -> Result<Vec<CommitNode>, git2::Error> {
    let mut revwalk = repo.revwalk()?;
    let mut commits_data = Vec::new();

    revwalk.push_head()?;

    for commit in revwalk {
        let id = commit?;
        let commit_obj = repo.find_commit(id)?;
        let parents: Vec<Oid> = commit_obj.parent_ids().collect();

        let message = commit_obj
            .summary()
            .unwrap_or("(no commit message)")
            .to_string();

        commits_data.push(CommitNode {
            id,
            parents,
            message,
        });
    }

    Ok(commits_data)
}

pub fn build_graph(commits: &[CommitNode]) -> CommitGraph {
    let mut graph_nodes = Vec::new();
    let mut graph_edges = Vec::new();

    for commit in commits {
        graph_nodes.push(GraphNode {
            commit_id: commit.id,
            message: commit.message.clone(),
            x: 0.0,
            y: 0.0,
        });

        for parent in &commit.parents {
            graph_edges.push(GraphEdge {
                from: *parent,
                to: commit.id,
                points: Vec::new(),
            });
        }
    }

    CommitGraph {
        nodes: graph_nodes,
        edges: graph_edges,
    }
}

pub fn layout_graph(graph: &mut CommitGraph) -> Result<(), graphlay::error::LayoutError> {
    let mut builder = GraphBuilder::new();
    let mut node_ids = HashMap::with_capacity(graph.nodes.len());

    for node in &graph.nodes {
        let graphlay_id = builder.add_box(Size::new(180.0, 64.0));
        node_ids.insert(node.commit_id, graphlay_id);
    }

    let mut edge_indices = Vec::new();

    for (index, edge) in graph.edges.iter().enumerate() {
        if let (Some(&source), Some(&target)) = (node_ids.get(&edge.from), node_ids.get(&edge.to)) {
            builder.connect(source, target);
            edge_indices.push(index);
        }
    }

    let input_graph = builder.build();

    let mut options = LayoutOptions::layered_default();
    options.direction = Direction::TopBottom;

    let drawing = calculate_layout(&input_graph, &options)?;

    for (node, placement) in graph.nodes.iter_mut().zip(&drawing.nodes) {
        node.x = placement.center.x;
        node.y = placement.center.y;
    }

    for edge in &mut graph.edges {
        edge.points.clear();
    }

    for (edge_index, route) in edge_indices.iter().zip(&drawing.edges) {
        graph.edges[*edge_index].points = route
            .points
            .iter()
            .map(|point| GraphPoint {
                x: point.x,
                y: point.y,
            })
            .collect();
    }

    let max_y = graph
        .nodes
        .iter()
        .map(|node| node.y)
        .fold(f64::NEG_INFINITY, f64::max);

    for node in &mut graph.nodes {
        node.y = max_y - node.y;
    }

    for edge in &mut graph.edges {
        for point in &mut edge.points {
            point.y = max_y - point.y;
        }
    }

    Ok(())
}
