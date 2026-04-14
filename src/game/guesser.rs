use crate::game::{self, tools::DigitEvaluationResult};
use rayon::prelude::*;
use std::collections::HashMap;

const FIRST_GUESS: &'static str = "salet";
fn encode_response(resp: &[DigitEvaluationResult; 5]) -> usize {
    let mut code = 0usize;

    for &r in resp {
        code *= 3;
        code += match r {
            DigitEvaluationResult::Green => 2,  // green
            DigitEvaluationResult::Yellow => 1, // yellow
            DigitEvaluationResult::Gray => 0,   // gray
        };
    }

    code
}
/// 計算給定猜測的香農熵
fn calculate_entropy(
    g: &String,
    possible_answers: &Vec<String>,
    freq_map: &HashMap<String, f64>,
) -> f64 {
    // 243 = 3^5 (Wordle 所有可能回應)
    let mut partitions = [0.0f64; 243];

    // Step 1: 累加「機率權重」
    for s in possible_answers {
        let resp = game::tools::eval_guess(g, s);
        let idx = encode_response(&resp); // 你需要實作這個
        let w = *freq_map.get(s).unwrap_or(&0.0);
        partitions[idx] += w;
    }

    // Step 2: 計算 weighted entropy
    let mut entropy = 0.0;

    for &p in &partitions {
        if p > 0.0 {
            entropy -= p * p.log2();
        }
    }

    entropy
}
/// 計算**最大香農熵**的最佳猜測
fn best_entropy_guess(
    candidates: &Vec<String>,
    possible_answers: &Vec<String>,
    freq_map: &HashMap<String, f64>,
) -> String {
    // 邊界情況：候選項過少時，直接返回第一個
    if candidates.len() <= 2 {
        return candidates[0].clone();
    }

    // 使用rayon並行計算每個候選項的熵，並找到熵最大的
    let (best, _) = candidates
        .par_iter()
        .map(|g| {
            let entropy = calculate_entropy(g, possible_answers, freq_map);
            (g, entropy)
        })
        .max_by(|a, b| {
            a.1.partial_cmp(&b.1).unwrap().then_with(|| {
                // 相同 entropy 時，選頻率最高的
                freq_map
                    .get(a.0)
                    .unwrap_or(&0.0)
                    .partial_cmp(freq_map.get(b.0).unwrap_or(&0.0))
                    .unwrap()
            })
        })
        .unwrap();

    best.clone()
}

/// Guesser 結構體：負責管理猜測過程和候選項範圍
pub struct Guesser {
    /// 當前的候選項列表（滿足所有已知約束的所有合法數字）
    possible_guesses: Vec<String>, // 全部合法猜測詞，永遠不變
    possible_answers: Vec<String>, // 會隨著遊戲進行 filter
}

impl Guesser {
    /// 創建一個新的Guesser，初始化包含所有10000個合法候選項
    pub fn new(candidates: Vec<String>, answers: Vec<String>) -> Self {
        Guesser {
            possible_guesses: candidates,
            possible_answers: answers,
        }
    }

    /// 獲取下一個最佳猜測
    ///
    /// 策略：
    /// - 第一次猜測（candidates.len() == 14855）：固定返回0123
    /// - 最後一次猜測（candidates.len() == 1）：返回唯一剩餘候選項
    /// - 中間猜測：計算並返回最大熵的候選項
    pub fn next_guess(&self, freq_map: &HashMap<String, f64>) -> String {
        if self.possible_answers.len() == 2315 {
            // 初始狀態：返回預定義的最優起始猜測
            String::from(FIRST_GUESS)
        } else if self.possible_answers.len() == 1 {
            // 只剩一個候選項時直接返回
            self.possible_answers[0].clone()
        } else {
            // 計算最大熵猜測
            best_entropy_guess(&self.possible_guesses, &self.possible_answers, freq_map)
        }
    }

    /// 根據Player的反饋更新候選項範圍
    ///
    /// 原理：給定猜測 g 和反饋 (a, b)，只保留那些與猜測 g 能產生
    /// 相同反饋 (a, b) 的候選項。這樣逐步縮小搜索空間。
    ///
    /// # 參數
    /// - `guess`: 上一次的猜測
    /// - `a`: Player給出的「正確位置正確數字」數量 (0-4)
    /// - `b`: Player給出的「錯誤位置正確數字」數量 (0-4)
    pub fn update(&mut self, guess: String, evaluation: &[DigitEvaluationResult; 5]) {
        // 只保留那些滿足 count_ab(guess, c) == (a, b) 的候選項 c
        self.possible_answers
            .retain(|c| game::tools::eval_guess(&guess, c) == *evaluation);
    }

    /// 返回當前剩餘候選項的數量
    pub fn remaining(&self) -> usize {
        self.possible_answers.len()
    }
}
