use std::time::Duration;
use tokio::time::sleep;
use std::collections::{HashMap, VecDeque, HashSet};

struct Graph {
    adj: HashMap<String, Vec<String>>,
}

impl Graph {
    async fn new() -> Self {
        Self {
            adj: HashMap::new(),
        }
    }
    
    async fn add_node(&mut self, name: &str) {
        self.adj.entry(name.to_string()).or_default();
    }

    async fn add_edge(&mut self, from: &str, to: &str) {
        self.adj
            .entry(from.to_string())
            .or_default()
            .push(to.to_string());

        self.adj
            .entry(to.to_string())
            .or_default()
            .push(from.to_string());
    }

    async fn get_neighbors(&self, name: &str) -> Option<&Vec<String>> {
        self.adj.get(name)
    }

    async fn bfs(&self, start: &str) -> Vec<String<>> {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut order = Vec::new();

        if self.adj.contains_key(start) {
            visited.insert(start.to_string());
            queue.push_back(start.to_string());
        }
        
        while let Some(current) = queue.pop_front() {
            order.push(current.clone());

            if let Some(neighbors) = self.adj.get(&current) {
                for neighbor in neighbors {
                    if !visited.contains(neighbor) {
                        visited.insert(neighbor.clone());
                        queue.push_back(neighbor.clone());
                    }
                }
            }
        }

        order
    }
}

#[tokio::main]
async fn main() {
    let mut graph = Graph::new().await;

    graph.add_edge("Alex", "Ivan").await;
    graph.add_edge("Alex", "Peter").await;
    graph.add_edge("Peter", "Ivan").await;
    graph.add_node("Valley").await;

    if let Some(friends) = graph.get_neighbors("Alex").await {
        println!("Connection of Alex: {:?}", friends );
    }

    println!("{:?}", graph.bfs("Alex").await);

}
