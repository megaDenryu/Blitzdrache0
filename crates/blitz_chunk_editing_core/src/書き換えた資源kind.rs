//! @explain チャンク編集の変更の範囲が、シーンのファイルのどの資源を書き換えたか。

use blitz_design::{MValueObject, M不変Data};

/// @explain 書き換えた資源Kindとは、チャンク編集の変更の範囲が、シーンのファイルのどの資源を書き換えたかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 書き換えた資源Kind {
    /// @explain 世界の格子の高さを書き換えた。
    高さ,
    /// @explain 世界の格子の材質を書き換えた。
    材質,
    /// @explain 1つのチャンクの散布の設定を書き換えた。
    散布,
    /// @explain 1つのチャンクの見下ろし図の下書きを書き換えた。正本は変えていない。
    見下ろし図の下書き,
    /// @explain 世界の格子の高さと材質を、同じ矩形で書き換えた。
    高さと材質,
    /// @explain シーン構造の1つか2つのチャンクの部分木を書き換えた。
    シーン構造,
    /// @explain シーンのファイル自身のアセットの識別子だけを書き換えた。
    アセットの識別子,
}

impl M不変Data for 書き換えた資源Kind {}
impl MValueObject for 書き換えた資源Kind {}
