//! === src/game/player.rs ===
//!
//! Player 模塊：秘密數字持有者
//!
//! Player負責：
//! 1. 隨機選擇並保存一個秘密的四位數字
//! 2. 根據Guesser的猜測給出「幾A幾B」的反饋

use crate::game;
use crate::game::tools::DigitEvaluationResult;
use game::tools::eval_guess;

use rand::seq::SliceRandom;
use rand::thread_rng;

/// Player 結構體：代表猜數字遊戲中秘密數字的持有者
pub struct Player {
    /// 秘密數字（4個不同的數字組成的四位數）
    secret: String,
}

impl Player {
    /// 創建一個新的Player，隨機選擇一個合法的秘密數字
    pub fn new(answer_list: &Vec<String>) -> Self {
        // 獲取所有10000個合法候選項
        let mut rng = thread_rng();
        // 隨機選擇其中之一作為秘密
        let secret = answer_list.choose(&mut rng).expect("沒有候選數字").clone();
        Player { secret }
    }

    /// 對Guesser的猜測進行回應，返回「幾A幾B」的評價
    pub fn respond(&self, guess: &String) -> [DigitEvaluationResult; 5] {
        eval_guess(&guess, &self.secret)
    }
}
