//! 画面から求めた操作: 利用者がキーで求めた、ファイルの操作(新しく作る・開く・保存する・閉じる)か履歴の操作(取り消す・やり直す)か道具へ渡すキーのどれかと、そのキーをまとめて押された順に受け取る工程。
//!
//! 3種類を1つの列挙にまとめるのは、同じ描画に Ctrl+Z と Ctrl+S が届いたとき、押された順(取り消してから保存する)で行うためである。種類ごとの列に分けると、片方を全部行ってからもう片方を行うことになり、順が入れ替わる。
//! 道具へ渡すキーも同じ列に載せるのは、筆のドラッグの途中に画面から求めた操作の列を捨てる規則(筆の契約6)を、Alt キーによる編集モードの循環にも同じ1か所で効かせるためである(画面の構成の契約3)。
//! キーは egui の入力から読む。層4は winit を知らないが、ウィンドウの出来事はすべて egui へ渡っており、egui はどの欄に焦点があってもキーの出来事を持つためである。入力欄に焦点があっても、取り消しはファイルの取り消しとして効く(操作と保存の約束の「取り消しとやり直し」)。
//! 参照: `_doc/設計/ネイティブ版エディターの操作と保存.md`「操作の対応表」「ファイルの開閉の手順」「取り消しとやり直し」。

use blitz_design::{M不変データ, M値オブジェクト};
use egui::{Key, KeyboardShortcut, Modifiers};

use super::{ファイルの操作, 履歴の操作, 道具へ渡すキー};

/// 画面から求めた操作とは、利用者がキーで求めた、ファイルの操作か履歴の操作か、道具の画面へ渡すキーのどれかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 画面から求めた操作 {
    /// ファイルを新しく作る・開く・保存する・閉じるのどれか。
    ファイル(ファイルの操作),
    /// 開いているファイルの直前の操作を取り消すか、取り消した操作をやり直すか。
    履歴(履歴の操作),
    /// 道具の画面が受ける Alt・エスケープ・デリートのキー。
    道具(道具へ渡すキー),
}

impl M不変データ for 画面から求めた操作 {}
impl M値オブジェクト for 画面から求めた操作 {}

/// 操作と、それを求めるキーの組み合わせ。Ctrl は macOS では Command に当たる。
/// 注意: egui は Shift と Alt を余分に押していても組み合わせに当たると判定するため、Ctrl+Shift+Z を Ctrl+Z より先に置く。後ろへ置くと Ctrl+Shift+Z が取り消しになる。
const 操作とキーの対応: [(画面から求めた操作, KeyboardShortcut); 7] = [
    (画面から求めた操作::ファイル(ファイルの操作::新しく作る), KeyboardShortcut::new(Modifiers::COMMAND, Key::N)),
    (画面から求めた操作::ファイル(ファイルの操作::開く), KeyboardShortcut::new(Modifiers::COMMAND, Key::O)),
    (画面から求めた操作::ファイル(ファイルの操作::保存する), KeyboardShortcut::new(Modifiers::COMMAND, Key::S)),
    (画面から求めた操作::ファイル(ファイルの操作::閉じる), KeyboardShortcut::new(Modifiers::COMMAND, Key::W)),
    (画面から求めた操作::履歴(履歴の操作::やり直す), KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z)),
    (画面から求めた操作::履歴(履歴の操作::やり直す), KeyboardShortcut::new(Modifiers::COMMAND, Key::Y)),
    (画面から求めた操作::履歴(履歴の操作::取り消す), KeyboardShortcut::new(Modifiers::COMMAND, Key::Z)),
];

impl 画面から求めた操作 {
    /// この描画の egui の入力から、押されたキーの組み合わせが求める操作を、出来事の届いた順に取り出す。道具のキーを受けるときは、エスケープキーとデリートキーも道具へ渡すキーとして取り出す。取り出したキーは egui の入力から消し、ほかの部品へ届けない。
    pub(crate) fn 押されたキーから押された順に取り出す(eguiの本体: &egui::Context, 道具のキーを受けるか: bool) -> Vec<Self> {
        let mut 取り出した操作 = Vec::new();
        eguiの本体.input_mut(|入力| {
            入力.events.retain(|出来事| match Self::押したキーを読む(出来事, 道具のキーを受けるか) {
                Some(操作) => {
                    取り出した操作.push(操作);
                    false
                }
                None => true,
            });
        });
        取り出した操作
    }

    // キーの出来事が求めるファイルの操作か履歴の操作か、道具のキーを受けるなら道具へ渡すキー。組み合わせの表を先に当てる。
    fn 押したキーを読む(出来事: &egui::Event, 道具のキーを受けるか: bool) -> Option<Self> {
        let 道具のキー = || {
            if 道具のキーを受けるか {
                道具へ渡すキー::押したキーから読む(出来事).map(Self::道具)
            } else {
                None
            }
        };
        Self::押したキーが求める操作(出来事).or_else(道具のキー)
    }

    // キーの押し下げ(押し続けたときの繰り返しを含む)の出来事が、対応の表のどの操作を求めるか。表の前にある組み合わせを先に当てる。
    fn 押したキーが求める操作(出来事: &egui::Event) -> Option<Self> {
        let egui::Event::Key {
            key: 押したキー,
            modifiers: 押していた修飾キー,
            pressed: true,
            ..
        } = 出来事
        else {
            return None;
        };
        操作とキーの対応
            .iter()
            .find(|(_, キー)| キー.logical_key == *押したキー && 押していた修飾キー.matches_logically(キー.modifiers))
            .map(|(操作, _)| *操作)
    }
}

#[cfg(test)]
#[path = "画面から求めた操作の定義/押された順の試験.rs"]
mod 押された順の試験;
