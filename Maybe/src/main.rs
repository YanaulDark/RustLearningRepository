use std::collections::{HashMap, HashSet, VecDeque};
use tokio::time::{sleep, Duration};
use tokio;


fn person_is_seller(name: &str) -> bool {
    name.ends_with('m') // пример: продавец манго — тот, чьё имя кончается на 'm'
}

fn search(graph: &HashMap<&str, Vec<&str>>, start: &str) -> bool {
    let mut search_queue: VecDeque<&str> = VecDeque::new();

    if let Some(neighbors) = graph.get(start) {
        search_queue.extend(neighbors.iter().copied());
    }

    let mut searched: HashSet<&str> = HashSet::new();

    while let Some(person) = search_queue.pop_front() {
        if !searched.contains(person) {
            if person_is_seller(person) {
                println!("{} is mango seller", person);
                return true;
            } else if let Some(neighbors) = graph.get(person) {
                search_queue.extend(neighbors.iter().copied());
                println!("{} not mango seller", person);
                searched.insert(person);
            }
        }
    }

    false
}


#[tokio::main]
async fn main() {
    println!("--------------START--------------");

    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();

    graph.insert("you", vec!["Alice", "Bob", "Claire"]);
    graph.insert("Bob", vec!["Anush", "Peggy"]);
    graph.insert("Alice", vec!["Peggy"]);
    graph.insert("Claire", vec!["John", "Tom"]);
    graph.insert("Anush", vec![]);
    graph.insert("Peggy", vec![]);
    graph.insert("Tom", vec![]);
    graph.insert("John", vec![]);

    search(&graph, "you");

    sleep(Duration::from_secs(20)).await;

    println!("---------------END---------------");


}
