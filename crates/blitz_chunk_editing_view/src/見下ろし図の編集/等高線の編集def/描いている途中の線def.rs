//! @explain @contract 描いている途中の線: 等高線のモードで左ボタンを押して足していった、まだ等高線にしていない頂点list。確定すると、新しく描く線の高さの「等高線を追加する」を求めて空になる。
//! モードを切り替えても、見下ろし図のタブを隠しても、描いている途中の線は消えない(操作の契約9)。

use blitz_chunk_editing_core::チャンク中心から測った水平の位置;
use blitz_chunk_editing_core::見下ろし図::{等高線, 等高線の形, 見下ろし図Command};
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::図の上の距離;
use blitz_math::メートル;
use sengen_egui::{図の点, 図形};

use crate::見下ろし図の編集::等高線の当たりdef::始点で閉じるか;
use crate::見下ろし図の編集::見下ろし図の図形def::{線と頂点の図形, 途中の線の描き方, 途中の色};
use crate::見下ろし図の編集::見下ろし図の座標def::to水平の位置;
use crate::見下ろし図の編集::見下ろし図の表示内容;

/// @explain 描いている途中の線とは、描いている途中の等高線の頂点list(描いていなければ空)のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 描いている途中の線(Vec<チャンク中心から測った水平の位置>);

impl M不変Data for 描いている途中の線 {}
impl MValueObject for 描いている途中の線 {}

impl 描いている途中の線 {
    pub fn empty() -> Self {
        Self(Vec::new())
    }

    pub fn 頂点list(&self) -> &[チャンク中心から測った水平の位置] {
        &self.0
    }

    /// @contract 図の点を頂点として末尾へ足した値。チャンクの外の点は足さない。
    #[must_use]
    pub fn 頂点を足した値(&self, 点: 図の点) -> Self {
        let mut 頂点list = self.0.clone();
        頂点list.extend(to水平の位置(点));
        Self(頂点list)
    }

    /// @explain 頂点が3つ以上あり、図の点が始点から半径(メートル)以内か。そのとき押すと閉じた線として確定する。
    pub fn 始点で閉じるか(&self, 点: 図の点, 半径: 図の上の距離) -> bool {
        始点で閉じるか(&self.0, 点, 半径)
    }

    /// @contract @explain 頂点listを線の高さの等高線にした「等高線を追加する」。頂点が無ければ求めない(操作の契約2)。
    pub fn 確定したコマンド(&self, 表示内容: &見下ろし図の表示内容, 形: 等高線の形, 線の高さ: メートル) -> Option<見下ろし図Command> {
        等高線::try_new(線の高さ, self.0.clone(), 形).ok().map(|等高線| 見下ろし図Command::等高線を追加する { 範囲: 表示内容.範囲(), 等高線 })
    }

    /// @explain 描いている途中の線を破線で描く図形。描いていなければ空の Vec を返す。
    pub fn 図形(&self) -> Vec<図形> {
        if self.0.is_empty() {
            return Vec::new();
        }
        線と頂点の図形(&self.0, 等高線の形::開いた線, 途中の線の描き方(), 途中の色())
    }
}
