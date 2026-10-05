//! 試験用の利用者のコマンドと、確かめた適用と、取り消しの材料と、確かめの失敗。
//! 取り消しの材料は、点の列については変更前の情報(戻す操作1つ)だけを持ち、導かれる変更については塗りと被覆の記録の変更前の値を持つ。

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum 道路点のコマンド {
    追加 { 升: usize },
    挿入 { 添字: usize, 升: usize },
    削除 { 添字: usize },
    移動 { 添字: usize, 升: usize },
}

// 適用・取り消し・やり直しが点を置いた升か、点を外した升。順序と件数を試験で見分けられるよう、層3が返す変更の範囲にする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 触った升(pub(super) usize);

pub(super) struct 確かめた道路点のコマンド(pub(super) 道路点のコマンド);

// 点の列を適用の前へ戻す操作。挿入と削除は互いに戻し合い、添字のずれを試験で確かめる。升は戻しが触る升であり、変更の範囲として返す。
pub(super) enum 点の列の戻し {
    末尾を削除 { 升: usize },
    添字を削除 { 添字: usize, 升: usize },
    挿入 { 添字: usize, 升: usize },
    移動 { 添字: usize, 升: usize },
}

pub(super) struct 道路点の取り消しの材料 {
    pub(super) 点の列の戻し: 点の列の戻し,
    pub(super) 塗り: Vec<u8>,
    pub(super) 被覆の記録: Vec<Option<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(super) enum 道路点を確かめられない理由 {
    #[error("添字{添字}が点の列(点の数{点の数})の外を指す")]
    添字が点の列の外 { 添字: usize, 点の数: usize },
    #[error("升{升}が塗りの格子の外を指す")]
    升が格子の外 { 升: usize },
}
