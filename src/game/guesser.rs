//! === src/game/guesser.rs ===
//!
//! 智能猜測引擎模塊
//!
//! 實現基於**最大香農熵**（Maximum Shannon Entropy）的最優猜測策略。
//!
//! ## 核心思想
//!
//! 在每次猜測時，選擇能夠**最大化熵**的候選項。最大化熵等於最小化平均案例複雜度，
//! 即選擇最能**平衡地分割候選範圍**的猜測，從而最快地收斂到正確答案。
//!
//! ## 算法流程
//!
//! 1. **初始化**：「猜測池」包含所有10000個合法候選項
//! 2. **第一次猜測**：固定使用0123（資訊理論上的最優起點）
//! 3. **後續猜測**：
//!    - 對於每個候選項，計算它作為猜測時能產生的所有可能反饋（A,B）分布
//!    - 計算該分布的香農熵
//!    - 選擇熵最大的候選項作為下一個猜測
//! 4. **更新候選範圍**：根據Player的A/B反饋，篩選出能產生該反饋的所有候選項

use crate::game::{self, tools::DigitEvaluationResult};
use rayon::prelude::*;
use std::{collections::HashMap, rc::Rc};

const FIRST_GUESS: &'static str = "salet";

/// 計算給定猜測的香農熵
fn calculate_entropy(g: &String, answers: &Vec<String>) -> f64 {
    let total = answers.len() as f64;
    let mut partitions: HashMap<[DigitEvaluationResult; 5], usize> = HashMap::new();
    for s in answers {
        let resp = game::tools::count_ab(&g, &s);
        *partitions.entry(resp).or_insert(0) += 1;
    }
    let mut entropy = 0.0;
    for &count in partitions.values() {
        if count > 0 {
            let p = count as f64 / total;
            entropy -= p * p.log2();
        }
    }
    entropy
}

/// 計算**最大香農熵**的最佳猜測
///
/// 對於給定的候選項集合，逐一評估每個候選項作為猜測時的熵值，
/// 選擇產生最高熵的候選項。這個策略最快地減少候選空間。
///
/// ## 香農熵的計算
///
/// 假設當前候選項為 C = {c₁, c₂, ..., cₙ}，
/// 對於每個候選猜測 g，計算：
///
/// 1. **成對反饋分布**：對所有 cᵢ ∈ C，計算 (a, b) = match(g, cᵢ)
///    得到反饋集合 {(a₁,b₁), (a₂,b₂), ..., (aₙ,bₙ)}
///
/// 2. **反饋計數**：統計每種反饋 (a,b) 在集合中出現的次數
///    partition[(a,b)] = 出現次數
///
/// 3. **熵計算**：
///    $$H(g) = -\sum_{(a,b)} p_{(a,b)} \log_2(p_{(a,b)})$$
///    
///    其中 $p_{(a,b)} = \frac{\text{count}_{(a,b)}}{n}$（反饋概率）
///
/// 4. **選擇**：選擇使 H(g) 最大的猜測 g*
///
/// ## 直觀理解
///
/// - 熵越高 = 反饋分布越均勻 = 候選項被分割得越均勻
/// - 均勻分割 = 無論獲得哪個反饋都能大幅減少候選範圍
/// - 這就是「minimax」的思想：最小化最壞情況下的平均步數
///
/// # 參數
/// - `candidates`: 當前的合法候選項列表
///
/// # 返回值
/// 熵最大的候選項（Code類型）
fn best_entropy_guess(candidates: &Vec<String>, answers: &Vec<String>) -> String {
    // 邊界情況：候選項過少時，直接返回第一個
    if candidates.len() <= 2 {
        return candidates[0].clone();
    }

    // 使用rayon並行計算每個候選項的熵，並找到熵最大的
    let (best, _) = candidates
        .par_iter()
        .map(|g| (g, calculate_entropy(&g, answers)))
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .unwrap();

    best.clone()
}

/// Guesser 結構體：負責管理猜測過程和候選項範圍
pub struct Guesser {
    /// 當前的候選項列表（滿足所有已知約束的所有合法數字）
    candidates: Vec<String>,
    answers: Rc<Vec<String>>,
}

impl Guesser {
    /// 創建一個新的Guesser，初始化包含所有10000個合法候選項
    pub fn new(candidates: Vec<String>, answers: Rc<Vec<String>>) -> Self {
        Guesser {
            candidates,
            answers: answers,
        }
    }

    /// 獲取下一個最佳猜測
    ///
    /// 策略：
    /// - 第一次猜測（candidates.len() == 14855）：固定返回0123
    /// - 最後一次猜測（candidates.len() == 1）：返回唯一剩餘候選項
    /// - 中間猜測：計算並返回最大熵的候選項
    pub fn next_guess(&self) -> String {
        if self.candidates.len() == 14855 {
            // 初始狀態：返回預定義的最優起始猜測
            String::from(FIRST_GUESS)
        } else if self.candidates.len() == 1 {
            // 只剩一個候選項時直接返回
            self.candidates[0].clone()
        } else {
            // 計算最大熵猜測
            best_entropy_guess(&self.candidates, &self.answers)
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
    pub fn update(&mut self, guess: String, evalutaion_result: &[DigitEvaluationResult; 5]) {
        // 只保留那些滿足 count_ab(guess, c) == (a, b) 的候選項 c
        self.candidates
            .retain(|c| game::tools::count_ab(&guess, &c) == *evalutaion_result);
    }

    /// 返回當前剩餘候選項的數量
    pub fn remaining(&self) -> usize {
        self.candidates.len()
    }
}
