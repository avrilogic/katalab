use std::collections::HashMap;

fn flight_log(tickets: Vec<String>) -> Vec<String> {
    let mut tickets = tickets;
    tickets.sort_unstable_by(|a, b| b.cmp(a));
    let mut hops: HashMap<String, Vec<String>> = HashMap::new();
    for t in &tickets {
        if let Some((a, b)) = t.split_once('-') {
            hops.entry(a.to_string()).or_default().push(b.to_string());
        }
    }
    let mut route = Vec::new();
    let mut stack = vec!["HOM".to_string()];
    while let Some(dock) = stack.last() {
        match hops.get_mut(dock).and_then(Vec::pop) {
            Some(next) => stack.push(next),
            None => route.extend(stack.pop()),
        }
    }
    route.reverse();
    route
}
