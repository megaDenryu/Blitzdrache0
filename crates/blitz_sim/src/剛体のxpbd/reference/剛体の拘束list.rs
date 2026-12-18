//! @explain 参照計算へ渡す4つの拘束のバッチの静的な引数の一覧。種類ごとの密なバッチ(判断10)の入力をひとつの値に束ね、使わない種類は空にする。

use super::connection_batch::添字付き接続拘束;
use super::point_distance_batch::添字付き点と剛体の距離拘束;
use super::target_batch::添字付き剛体の目標拘束;
use super::twist_batch::添字付きねじり拘束;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct 剛体の拘束List {
    剛体の目標拘束: Vec<添字付き剛体の目標拘束>,
    接続拘束: Vec<添字付き接続拘束>,
    ねじり拘束: Vec<添字付きねじり拘束>,
    点と剛体の距離拘束: Vec<添字付き点と剛体の距離拘束>,
}

impl blitz_design::M不変Data for 剛体の拘束List {}

impl 剛体の拘束List {
    #[must_use]
    pub fn with剛体の目標拘束(self, 剛体の目標拘束: Vec<添字付き剛体の目標拘束>) -> Self {
        Self { 剛体の目標拘束, ..self }
    }

    #[must_use]
    pub fn with接続拘束(self, 接続拘束: Vec<添字付き接続拘束>) -> Self {
        Self { 接続拘束, ..self }
    }

    #[must_use]
    pub fn withねじり拘束(self, ねじり拘束: Vec<添字付きねじり拘束>) -> Self {
        Self { ねじり拘束, ..self }
    }

    #[must_use]
    pub fn with点と剛体の距離拘束(self, 点と剛体の距離拘束: Vec<添字付き点と剛体の距離拘束>) -> Self {
        Self { 点と剛体の距離拘束, ..self }
    }

    pub fn 剛体の目標拘束(&self) -> &[添字付き剛体の目標拘束] {
        &self.剛体の目標拘束
    }

    pub fn 接続拘束(&self) -> &[添字付き接続拘束] {
        &self.接続拘束
    }

    pub fn ねじり拘束(&self) -> &[添字付きねじり拘束] {
        &self.ねじり拘束
    }

    pub fn 点と剛体の距離拘束(&self) -> &[添字付き点と剛体の距離拘束] {
        &self.点と剛体の距離拘束
    }

    // @purpose 参照計算へ所有権を移し、一覧の複製を避ける。
    pub(super) fn into四種類の拘束(self) -> (Vec<添字付き剛体の目標拘束>, Vec<添字付き接続拘束>, Vec<添字付きねじり拘束>, Vec<添字付き点と剛体の距離拘束>) {
        (self.剛体の目標拘束, self.接続拘束, self.ねじり拘束, self.点と剛体の距離拘束)
    }
}
