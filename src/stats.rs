/// Score tracking and level statistics.

pub struct LevelStats {
    pub kills: usize,
    pub total_enemies: usize,
    pub items: usize,
    pub total_items: usize,
    pub secrets: usize,
    pub total_secrets: usize,
    pub time: f64,
    pub par_time: f64,
}

impl LevelStats {
    pub fn new(total_enemies: usize, total_items: usize, total_secrets: usize, par_time: f64) -> Self {
        LevelStats {
            kills: 0,
            total_enemies,
            items: 0,
            total_items,
            secrets: 0,
            total_secrets,
            time: 0.0,
            par_time,
        }
    }

    pub fn kill_pct(&self) -> usize {
        if self.total_enemies == 0 { 100 } else { (self.kills * 100) / self.total_enemies }
    }

    pub fn item_pct(&self) -> usize {
        if self.total_items == 0 { 100 } else { (self.items * 100) / self.total_items }
    }

    pub fn secret_pct(&self) -> usize {
        if self.total_secrets == 0 { 100 } else { (self.secrets * 100) / self.total_secrets }
    }

    pub fn score(&self) -> u32 {
        let kill_score = self.kills as u32 * 100;
        let item_score = self.items as u32 * 50;
        let secret_score = self.secrets as u32 * 200;
        let time_bonus = if self.time < self.par_time {
            ((self.par_time - self.time) * 10.0) as u32
        } else {
            0
        };
        kill_score + item_score + secret_score + time_bonus
    }
}

pub struct GameStats {
    pub levels: Vec<LevelStats>,
    pub total_score: u32,
}

impl GameStats {
    pub fn new() -> Self {
        GameStats {
            levels: Vec::new(),
            total_score: 0,
        }
    }

    pub fn finish_level(&mut self, stats: LevelStats) {
        self.total_score += stats.score();
        self.levels.push(stats);
    }
}
