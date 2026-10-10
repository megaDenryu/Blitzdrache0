//! 可視判定と個体別LODの配線。束ごとの可視材料と個体別の段の記憶を保持し、毎フレームカメラ視錐台と距離区分ごとの光空間直方体を作って群ごとに描く個体の並びを決め、レンダラーが読むID列・段のパス別区間・選択の一覧へ写す。
//! 判定と選択の規則そのものはエンジン側の純ロジックが持ち、ここは材料の出し入れと呼び出しだけを行う。
//! 判定範囲の組み立ては`judgment_range`、距離の刻みと幅は`settings`、束の出入りは`registry`、1フレームの走査は`frame_select`にある。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「可視判定」「個体別LOD」、`_doc/設計/空と時間帯と遠距離シャドウ.md`「可視ID列の距離区分別の区間(4区分並べの後継)」

#[path = "visibility/registry.rs"]
mod registry;
#[path = "visibility/settings.rs"]
mod settings;
#[path = "visibility/tray.rs"]
mod tray;
#[path = "visibility/フレームごとの選択.rs"]
mod フレームごとの選択;
#[path = "visibility/判定範囲の組def.rs"]
mod 判定範囲の組def;

use blitz_engine::個体詳細段選択設定;
use blitz_math::{クリップ, ワールド, 変換, 大域ワールド位置};
use blitz_render::{ライティング入力, 描画束ID};

use crate::error::起動Error;
use blitz_scene_conversion::群可視材料の登録;
pub(in crate::app) use settings::選別のつまみ;
pub(super) use tray::可視選択受け皿;
pub(crate) use tray::選別の計器;

pub(super) struct 可視判定配線 {
    つまみ: 選別のつまみ, // 起動指定で切るつまみ。互いに独立に働く(`settings`が意味を持つ)
    設定: 個体詳細段選択設定,
    台帳: registry::群可視材料台帳,
    受け皿: 可視選択受け皿,
}

impl 可視判定配線 {
    pub(super) fn new(つまみ: 選別のつまみ) -> Self {
        Self {
            つまみ,
            設定: settings::段の閾値設定を作る(),
            台帳: registry::群可視材料台帳::default(),
            受け皿: 可視選択受け皿::new(),
        }
    }

    pub(super) fn 束を登録する(&mut self, 束id: 描画束ID, 登録一覧: Vec<群可視材料の登録>) {
        self.台帳.束を登録する(束id, 登録一覧);
    }

    pub(super) fn 束を解除する(&mut self, 束id: 描画束ID) {
        self.台帳.束を解除する(束id);
    }

    pub(super) fn 全束を解除する(&mut self) {
        self.台帳.全束を解除する();
    }

    /// カメラ更新の後、描画入力の組み立てより前に呼ぶ。カメラ視錐台と距離区分ごとの直方体はすべてカメラ相対フレームで導く(`judgment_range`)。
    pub(super) fn try_判定する(&mut self, ビュー射影: 変換<ワールド, クリップ>, ライティング: ライティング入力, カメラ大域原点: 大域ワールド位置) -> Result<(), 起動Error> {
        let 判定範囲 = 判定範囲の組def::try_判定範囲の組を組み立てる(ビュー射影, ライティング, カメラ大域原点)?;
        self.受け皿.空にする();
        self.受け皿.set解像度密度(判定範囲.解像度密度);
        let 計数 = フレームごとの選択::try_一フレーム分を選ぶ(&mut フレームごとの選択::選択の条件 {
            視錐台: 判定範囲.カメラ,
            距離区分別のライト: 判定範囲.距離区分別のライト,
            カメラ大域原点,
            つまみ: self.つまみ,
            段選択: settings::段選択方式を選ぶ(self.つまみ.段選択有効, self.設定),
            台帳: &mut self.台帳,
            受け皿: &mut self.受け皿,
        })?;
        self.受け皿.set計数(計数);
        Ok(())
    }

    /// 直近のフレームの計器。計数・解像度密度・距離分布を一組で返す(別々に取ると違うフレームの値を並べうる)。
    pub(super) fn 直近の計器(&self) -> 選別の計器 {
        self.受け皿.計器()
    }

    /// 起動から現在までに個体の段が入れ替わった延べ回数。ヒステリシス帯の内側での往復で段が振動していないことを見る。
    pub(super) fn 段切替回数(&self) -> u64 {
        self.台帳.段切替回数()
    }

    /// 現在登録されている群の件数。束の追加で材料と段の記憶が生まれ、解除で漏れなく消えることを、実行の外からこの数で見る。
    pub(super) fn 登録数(&self) -> usize {
        self.台帳.登録数()
    }

    /// 描画入力へ借用で渡す間だけ受け皿を呼び出し元へ預ける。確保した容量を次のフレームへ持ち越すため、同じフレームのうちに返す。
    /// 注意: 預けている間の受け皿は空である。この型へ選択を読む処理を足すときは、預ける前か返した後に読む。
    pub(super) fn 受け皿を預ける(&mut self) -> 可視選択受け皿 {
        std::mem::take(&mut self.受け皿)
    }

    pub(super) fn 受け皿を戻す(&mut self, 受け皿: 可視選択受け皿) {
        self.受け皿 = 受け皿;
    }
}
