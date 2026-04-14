//! === src/game/tools.rs ===
//!
//! 遊戲工具模塊：核心算法
//!
//! 包含兩個關鍵函數：
//! 1. `count_ab`: 計算「幾A幾B」的評價標準
//! 2. `generate_all`: 生成所有10000個合法候選項

use std::cmp::min;

/// 計算「幾A幾B幾C」的評價標準
///
/// Wordle 規則
/// A：位置正確且字母正確
/// B：位置不正確，但字母有出現
/// C：位置不正確，且字母不出現
///
/// ## 算法說明

pub fn count_ab(guess: &str, secret: &str) -> (usize, usize) {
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

    let mut a = 0;
    let mut b = 0;
    // 計數表：用於統計不匹配位置上各數字的出現次數
    let mut counts_g = [0; 26]; // counts_g[d] = 猜測中不匹配位置上字母 d 出現的次數
    let mut counts_s = [0; 26]; // counts_s[d] = 秘密中不匹配位置上字母 d 出現的次數

    // 第一遍：計算 A，同時記錄不匹配位置上的數字頻率
    for i in 0..5 {
        if g[i] == s[i] {
            // 位置和數字都相同
            a += 1;
        } else {
            // 不匹配：記錄在計數表中供B計算使用
            counts_g[g[i] as usize - 'a' as usize] += 1;
            counts_s[s[i] as usize - 'a' as usize] += 1;
        }
    }

    // 第二遍：計算 B（數字對但位置不對）
    // 遍歷每個可能的字母，取猜測和秘密中該數字頻率的交集
    for i in 0..26 {
        b += min(counts_g[i], counts_s[i]);
    }

    (a, b)
}

mod tests {

    #[test]
    pub fn test_count_ab() {
        use crate::game::tools::count_ab;

        assert_eq!(count_ab("abcde", "abcde"), (5, 0));
        assert_eq!(count_ab("abccc", "ccccc"), (3, 0));
    }
}
