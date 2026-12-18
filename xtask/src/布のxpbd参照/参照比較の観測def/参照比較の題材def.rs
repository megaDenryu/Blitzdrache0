//! @explain 参照比較の題材: 布XPBD参照比較の行(題材)から採る値。刻みと反復の条件と、拘束の構成(距離・目標・曲げ)を持つ。

use crate::acceptance::{判定Error, 判定の名前, 報告の行, 検収Error};

/// @coupled 布の刻み幅は時間の規律の正本(`crates/blitz_world_execution/src/世界実行def/刻みの秒数.rs`)と同じ値でなければならず、ここが持つ写しは
/// `cargo xtask conform`の定数の組(`conform/シェーダーの定数/table/時間の刻み.rs`)が正本と突き合わせる。
const 正本の基本刻みの秒: f64 = 1.0 / 60.0;
/// @external @purpose 報告の刻み幅は単精度で出るため、倍精度の写しとの差は単精度の丸め(1.2e-10秒)であり、その100倍を許容にする。
const 刻み幅の許容秒: f64 = 1.0e-8;

pub(in super::super) struct 参照比較の題材 {
    pub(in super::super) 刻み数: u32,
    pub(in super::super) 刻み幅の秒: f64,
    pub(in super::super) 反復回数: u32,
    pub(in super::super) コンプライアンス: f64,
    pub(in super::super) 色の数: u32,
    pub(in super::super) 目標拘束の数: u32,
    pub(in super::super) 曲げ拘束の数: u32,
    pub(in super::super) 曲げの色の数: u32,
    pub(in super::super) 曲げのコンプライアンス: f64,
}

impl 参照比較の題材 {
    /// @explain 題材の行(見出し「布XPBD参照比較」)から読む。
    pub(in super::super) fn try_parse報告の行(行: &報告の行) -> Result<Self, 検収Error> {
        Ok(Self {
            刻み数: 行.try_parse等号で結ばれた語("刻み数")?,
            刻み幅の秒: 行.try_parse等号で結ばれた語("刻み幅")?,
            反復回数: 行.try_parse等号で結ばれた語("反復回数")?,
            コンプライアンス: 行.try_parse等号で結ばれた語("コンプライアンス")?,
            色の数: 行.try_parse等号で結ばれた語("色の数")?,
            目標拘束の数: 行.try_parse等号で結ばれた語("目標拘束の数")?,
            曲げ拘束の数: 行.try_parse等号で結ばれた語("曲げ拘束の数")?,
            曲げの色の数: 行.try_parse等号で結ばれた語("曲げの色の数")?,
            曲げのコンプライアンス: 行.try_parse等号で結ばれた語("曲げのコンプライアンス")?,
        })
    }

    /// @explain 参照比較の要約の前半。条件(コンプライアンス・刻み・反復)と拘束の構成を言う。
    pub(in super::super) fn 要約の断片(&self) -> String {
        format!(
            "(コンプライアンス{:.0e}・曲げ{:.0e})は刻み{}本×反復{}回・{}色・目標拘束{}本・曲げ拘束{}本{}色",
            self.コンプライアンス, self.曲げのコンプライアンス, self.刻み数, self.反復回数, self.色の数, self.目標拘束の数, self.曲げ拘束の数, self.曲げの色の数
        )
    }

    /// @contract @explain 進めた刻み数が正であること。比較のフレーム数と同じ本数だけ進んでいることを見る。名付けるは、量の名前から実行ごとの判定の名前を作る。
    pub(in super::super) fn check刻み数が正であること(&self, 名付ける: &impl Fn(&str) -> 判定の名前) -> Result<(), 判定Error> {
        名付ける("進めた刻み数(比較のフレーム数と同じ本数だけ進んでいる)").check正であること(f64::from(self.刻み数))
    }

    /// @contract @explain 布の刻み幅が、時間の規律の正本の基本刻みと許容の内で一致すること。名付けるは、量の名前から実行ごとの判定の名前を作る。
    pub(in super::super) fn check刻み幅が正本の基本刻みに合うこと(&self, 名付ける: &impl Fn(&str) -> 判定の名前) -> Result<(), 判定Error> {
        名付ける("布の刻み幅と時間の規律の正本の基本刻みとの差").check上限((self.刻み幅の秒 - 正本の基本刻みの秒).abs(), 刻み幅の許容秒)
    }

    /// @contract @purpose 目標拘束の数が正であること。目標拘束の数は上端行32本と掴みの枠1本の33本であり、0本だと目標拘束の工程が積まれずに旧経路と区別がつかない。名付けるは、量の名前から実行ごとの判定の名前を作る。
    pub(in super::super) fn check目標拘束が積まれていること(&self, 名付ける: &impl Fn(&str) -> 判定の名前) -> Result<(), 判定Error> {
        名付ける("目標拘束の数(上端行の固定と掴みの枠が目標拘束として積まれている)").check正であること(f64::from(self.目標拘束の数))
    }

    /// @contract @purpose 曲げ拘束の数が正であること。一辺32の格子で2821本であり、0本だと曲げ拘束の工程が積まれずに旧経路と区別がつかない。名付けるは、量の名前から実行ごとの判定の名前を作る。
    pub(in super::super) fn check曲げ拘束が積まれていること(&self, 名付ける: &impl Fn(&str) -> 判定の名前) -> Result<(), 判定Error> {
        名付ける("曲げ拘束の数(内側の辺ごとの曲げ拘束が積まれている)").check正であること(f64::from(self.曲げ拘束の数))
    }
}
