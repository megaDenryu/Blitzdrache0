//! @explain @contract ゲームの開発用の画面。本体が開く開発用の画面のトレイトを実装し、パス別GPU時間・フレーム時間・検証層の指摘件数・露出とブレンドのスライダーの画面(開発パネル)と、操作の一覧と移動とカメラの計器の画面を、画面の左上に重ねる。
//! 持つのは、重ねるか(F3で切り替える。起動の時点から重ねる)・フレーム時間の移動平均・スライダーの編集中の値である。露出とブレンドの今の値は本体が持ち、この型は編集した結果を操作として返すだけにする。
//! スライダーの編集中の値は1回の描画機会の中だけで持つ。描画機会の始まりで捨て、その描画機会の最初の描画で、材料の表示設定から作り直す。描画機会をまたいでコピーを持たないため、値の出どころは本体の表示設定の1つである。

#[path = "ゲームの開発用の画面def/ゲームの計器パネル.rs"]
mod ゲームの計器パネル;
#[path = "ゲームの開発用の画面def/フレーム時間計測def.rs"]
mod フレーム時間計測def;
#[path = "ゲームの開発用の画面def/編集中の表示設定def.rs"]
mod 編集中の表示設定def;
#[path = "ゲームの開発用の画面def/開発パネル.rs"]
mod 開発パネル;

use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

use blitz_app::{表示設定の操作, 開発用の画面, 開発用の画面の材料};
use フレーム時間計測def::フレーム時間計測;
use 編集中の表示設定def::編集中の表示設定;

pub(crate) struct ゲームの開発用の画面 {
    重ねるか: bool,
    フレーム時間: フレーム時間計測,
    編集中の表示設定: Option<編集中の表示設定>, // 描画機会のあいだだけ存在する。描画機会の始まりで捨て、最初の描画で作る
}

impl ゲームの開発用の画面 {
    /// @explain 起動の時点から重ねる開発用の画面を作る。
    pub(crate) fn new() -> Self {
        Self {
            重ねるか: true,
            フレーム時間: フレーム時間計測::new(),
            編集中の表示設定: None,
        }
    }
}

impl 開発用の画面 for ゲームの開発用の画面 {
    fn 重ねるか(&self) -> bool {
        self.重ねるか
    }

    // @contract @explain F3キーを押した瞬間のみ(押しっぱなしの連打を除く)、重ねるかを切り替える。
    fn onメインのウインドウのイベント(&mut self, イベント: &WindowEvent) {
        let WindowEvent::KeyboardInput {
            event: KeyEvent {
                physical_key: PhysicalKey::Code(KeyCode::F3),
                state: ElementState::Pressed,
                repeat: false,
                ..
            },
            ..
        } = イベント
        else {
            return;
        };
        self.重ねるか = !self.重ねるか;
    }

    // @purpose 重ねるかに関わらずフレーム時間を記録するのは、重ねない描画機会のあいだも経過時間を反映し続け、再び重ねた直後から正しい移動平均を得られるようにするためである。
    fn on描画機会の始まり(&mut self) {
        self.フレーム時間.記録する();
        self.編集中の表示設定 = None;
    }

    fn render画面(&mut self, コンテキスト: &egui::Context, 材料: &開発用の画面の材料) -> Vec<表示設定の操作> {
        let 編集中 = self.編集中の表示設定.get_or_insert_with(|| 編集中の表示設定::from表示設定(材料.表示設定()));
        開発パネル::render開発パネル(コンテキスト, 材料, self.フレーム時間.移動平均ミリ秒(), 編集中);
        if let Some(計器) = 材料.移動とカメラの計器() {
            ゲームの計器パネル::render移動とカメラの計器(コンテキスト, 計器);
        }
        編集中.to表示設定の操作list()
    }
}
