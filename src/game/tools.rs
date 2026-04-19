#[derive(Clone, Copy, Eq, PartialEq, Debug, Hash)]
pub enum DigitEvaluationResult {
    Green,  // 位置、字母正確
    Yellow, // 位置不對
    Gray,   // 沒有出現
}

/// 計算五個單字的評價
pub fn eval_guess(guess: &str, secret: &str) -> [DigitEvaluationResult; 5] {
    // 提取猜測的各位數字
    let g = [
        guess.chars().nth(0).unwrap(),
        guess.chars().nth(1).unwrap(),
        guess.chars().nth(2).unwrap(),
        guess.chars().nth(3).unwrap(),
        guess.chars().nth(4).unwrap(),
    ];

    // 提取秘密的各位數字
    let s = [
        secret.chars().nth(0).unwrap(),
        secret.chars().nth(1).unwrap(),
        secret.chars().nth(2).unwrap(),
        secret.chars().nth(3).unwrap(),
        secret.chars().nth(4).unwrap(),
    ];

    let mut results = [DigitEvaluationResult::Gray; 5];

    // 第一遍：計算 A，同時記錄不匹配位置上的數字頻率
    for i in 0..5 {
        if g[i] == s[i] {
            // 位置和數字都相同
            results[i] = DigitEvaluationResult::Green;
        } else {
            // 看有沒有在S出現
            if s.iter().find(|&c| *c == g[i]).is_some() {
                results[i] = DigitEvaluationResult::Yellow;
            }
        }
    }

    results
}

mod tests {

    #[test]
    pub fn test_eval_guess() {
        use crate::game::tools::{
            DigitEvaluationResult::Gray, DigitEvaluationResult::Green, eval_guess,
        };

        assert_eq!(
            eval_guess("abcde", "abcde"),
            [Green, Green, Green, Green, Green]
        );
        assert_eq!(
            eval_guess("abccc", "ccccc"),
            [Gray, Gray, Green, Green, Green]
        );
    }
}
