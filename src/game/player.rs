use crate::game;
use crate::game::tools::DigitEvaluationResult;
use game::tools::eval_guess;

use rand::seq::SliceRandom;
use rand::thread_rng;

/// Player爲Wordle的出題者
pub struct Player {
    /// 秘密數字（4個不同的數字組成的四位數）
    secret: String,
}

impl Player {
    /// 創建一個新的Player，隨機選擇一個合法的秘密數字
    pub fn new(answer_list: &Vec<String>) -> Self {
        let mut rng = thread_rng();
        let secret = answer_list.choose(&mut rng).expect("沒有候選數字").clone();
        Player { secret }
    }

    /// 對Guesser的猜測進行回應，返回評價
    pub fn respond(&self, guess: &String) -> [DigitEvaluationResult; 5] {
        eval_guess(&guess, &self.secret)
    }
}
