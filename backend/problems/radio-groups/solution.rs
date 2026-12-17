struct Circles {
    leader: Vec<usize>,
    size: Vec<usize>,
}

impl Circles {
    fn find(&mut self, mut x: usize) -> usize {
        while self.leader[x] != x {
            self.leader[x] = self.leader[self.leader[x]];
            x = self.leader[x];
        }
        x
    }

    /// Joins the circles of a and b; false if they were one already.
    fn join(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b {
            return false;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.leader[b] = a;
        self.size[a] += self.size[b];
        true
    }
}

fn count_groups(n: i64, links: Vec<Vec<i64>>) -> i64 {
    let n = n as usize;
    let mut circles = Circles { leader: (0..n).collect(), size: vec![1; n] };
    let mut groups = n as i64;
    for l in &links {
        if circles.join(l[0] as usize, l[1] as usize) {
            groups -= 1;
        }
    }
    groups
}
