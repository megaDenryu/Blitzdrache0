//! @explain @see UIテクスチャを拡大して描くときと縮小して描くときの、画素の補間の指定。登録のときに受け、そのテクスチャを読むサンプラーを選ぶ。
//! 見下ろし図の下地のように画素をそのまま見せる画像は最近傍を指定し、文字や図形のようになめらかに見せる画像は線形を指定する。
//! 参照: `.claude/GlobalAI/skills/エディター制作.md` 第1条(暗黙の補間を表示へ入れない)。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 画素の補間 {
    /// @explain 最も近い1画素の色をそのまま使う。
    最近傍,
    /// @explain 周りの4画素の色を距離に応じて混ぜる。
    線形,
}

/// @explain UIテクスチャの補間とは、UIテクスチャを拡大して描くときの画素の補間と、縮小して描くときの画素の補間の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UIテクスチャの補間 {
    拡大: 画素の補間,
    縮小: 画素の補間,
}

impl UIテクスチャの補間 {
    pub fn new(拡大: 画素の補間, 縮小: 画素の補間) -> Self {
        Self { 拡大, 縮小 }
    }

    pub fn 拡大するときの補間(&self) -> 画素の補間 {
        self.拡大
    }

    pub fn 縮小するときの補間(&self) -> 画素の補間 {
        self.縮小
    }
}
