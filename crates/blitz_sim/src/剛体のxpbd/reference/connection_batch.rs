//! @explain 剛体と剛体の接続拘束の密なバッチ(判断10): 2つの剛体の識別子と局所点とコンプライアンスと一細分内の乗数を同じ添字で持つ。

use super::super::error::剛体の参照計算Error;
use super::super::接続拘束::{接続拘束の一刻みの係数, 接続拘束の引数};
use super::super::接続拘束の一回の射影の結果def::接続拘束の一回の射影の結果;
use super::細分の中の剛体def::細分の中の剛体;
use crate::xpbd::{ラグランジュ乗数, 刻み幅};
use crate::剛体の状態と作用::剛体の識別子;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 添字付き接続拘束 {
    pub 第1の剛体: 剛体の識別子,
    pub 第2の剛体: 剛体の識別子,
    pub 引数: 接続拘束の引数,
}

pub(super) struct 接続拘束のバッチ {
    拘束一覧: Vec<添字付き接続拘束>,
    係数一覧: Vec<接続拘束の一刻みの係数>,
    乗数一覧: Vec<ラグランジュ乗数>,
}

impl 接続拘束のバッチ {
    pub(super) fn try_new(拘束一覧: Vec<添字付き接続拘束>, 刻み幅: 刻み幅) -> Result<Self, 剛体の参照計算Error> {
        let mut 係数一覧 = Vec::with_capacity(拘束一覧.len());
        for 拘束 in &拘束一覧 {
            if 拘束.第1の剛体 == 拘束.第2の剛体 {
                return Err(剛体の参照計算Error::同じ剛体を結ぶ拘束 { 剛体: 拘束.第1の剛体 });
            }
            係数一覧.push(拘束.引数.try_calc刻み幅で解く係数(刻み幅)?);
        }
        Ok(Self {
            乗数一覧: vec![ラグランジュ乗数::零(); 拘束一覧.len()],
            拘束一覧,
            係数一覧,
        })
    }

    pub(super) fn set乗数を零(&mut self) {
        self.乗数一覧.iter_mut().for_each(|乗数| *乗数 = ラグランジュ乗数::零());
    }

    pub(super) fn 乗数一覧(&self) -> &[ラグランジュ乗数] {
        &self.乗数一覧
    }

    // @explain 並びの順に射影し、2つの補正を直ちに各剛体の予測へ足す(逐次)。
    pub(super) fn 一回反復する(&mut self, 剛体list: &mut [細分の中の剛体]) {
        for (添字, 拘束) in self.拘束一覧.iter().enumerate() {
            let (a, b) = (拘束.第1の剛体.配列添字(), 拘束.第2の剛体.配列添字());
            let 結果 = self.係数一覧[添字].一回射影する(&剛体list[a].参加者(), &剛体list[b].参加者(), self.乗数一覧[添字]);
            if let 接続拘束の一回の射影の結果::補正した {
                第1の補正: 補正第1,
                第2の補正: 補正第2,
                更新後のラグランジュ乗数,
            } = 結果
            {
                剛体list[a] = 剛体list[a].補正を適用した剛体(&補正第1);
                剛体list[b] = 剛体list[b].補正を適用した剛体(&補正第2);
                self.乗数一覧[添字] = 更新後のラグランジュ乗数;
            }
        }
    }
}
