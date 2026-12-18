//! @explain @coupled CLIで選ぶ表示物の種別: 粒子系のテスト対象。布シミュレーションの作り方は動いている世界の木が持つ。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 粒子表示モード {
    なし,
    粒子トイ,
}
