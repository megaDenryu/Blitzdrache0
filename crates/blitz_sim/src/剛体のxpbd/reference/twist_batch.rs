//! 剛体と剛体のねじり拘束の密なバッチ(判断10): 2つの剛体の識別子と静止の相対姿勢と軸とコンプライアンスと一細分内の回転の乗数を同じ添字で持つ。

use super::super::error::剛体の参照計算Error;
use super::super::ねじり拘束::{ねじり拘束の一刻みの係数, ねじり拘束の引数};
use super::super::ねじり拘束の一回の射影の結果def::ねじり拘束の一回の射影の結果;
use super::super::回転のラグランジュ乗数def::回転のラグランジュ乗数;
use super::細分の中の剛体def::細分の中の剛体;
use crate::xpbd::刻み幅;
use crate::剛体の状態と作用::剛体の識別子;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 添字付きねじり拘束 {
    pub 剛体第1: 剛体の識別子,
    pub 剛体第2: 剛体の識別子,
    pub 引数: ねじり拘束の引数,
}

pub(super) struct ねじり拘束のバッチ {
    拘束一覧: Vec<添字付きねじり拘束>,
    係数一覧: Vec<ねじり拘束の一刻みの係数>,
    乗数一覧: Vec<回転のラグランジュ乗数>,
}

impl ねじり拘束のバッチ {
    pub(super) fn try_new(拘束一覧: Vec<添字付きねじり拘束>, 刻み幅: 刻み幅) -> Result<Self, 剛体の参照計算Error> {
        let mut 係数一覧 = Vec::with_capacity(拘束一覧.len());
        for 拘束 in &拘束一覧 {
            if 拘束.剛体第1 == 拘束.剛体第2 {
                return Err(剛体の参照計算Error::同じ剛体を結ぶ拘束 { 剛体: 拘束.剛体第1 });
            }
            係数一覧.push(拘束.引数.try_calc刻み幅で解く係数(刻み幅)?);
        }
        Ok(Self {
            乗数一覧: vec![回転のラグランジュ乗数::零(); 拘束一覧.len()],
            拘束一覧,
            係数一覧,
        })
    }

    pub(super) fn set乗数を零(&mut self) {
        self.乗数一覧.iter_mut().for_each(|乗数| *乗数 = 回転のラグランジュ乗数::零());
    }

    pub(super) fn 乗数一覧(&self) -> &[回転のラグランジュ乗数] {
        &self.乗数一覧
    }

    // 並びの順に射影し、2つの回転の補正を直ちに各剛体の予測へ足す(逐次)。
    pub(super) fn try_一回反復する(&mut self, 剛体一覧: &mut [細分の中の剛体]) -> Result<(), 剛体の参照計算Error> {
        for (添字, 拘束) in self.拘束一覧.iter().enumerate() {
            let (a, b) = (拘束.剛体第1.配列添字(), 拘束.剛体第2.配列添字());
            let 結果 = self.係数一覧[添字].try_一回射影する(&剛体一覧[a].参加者(), &剛体一覧[b].参加者(), self.乗数一覧[添字])?;
            if let ねじり拘束の一回の射影の結果::補正した {
                補正a, 補正b, 更新後のラグランジュ乗数
            } = 結果
            {
                剛体一覧[a] = 剛体一覧[a].補正を適用した剛体(&補正a);
                剛体一覧[b] = 剛体一覧[b].補正を適用した剛体(&補正b);
                self.乗数一覧[添字] = 更新後のラグランジュ乗数;
            }
        }
        Ok(())
    }
}
