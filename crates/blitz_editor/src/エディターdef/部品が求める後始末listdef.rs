//! 部品が求める後始末List: 部品の操作の結果1つから変えた、エディターが続けて行う後始末の命令の並び。並びの順に行う。
//! 部品の結果の型のうち、このクレートの外か部品の外にあるもの(層4のファイルの操作の結果・再生の層の停止の答え)から作る口も、この型が持つ。部品の中にある結果の型(道具の操作の結果・タイムラインのパネルの変更を当てた結果など)は、自分の `into後始末list` でこの型へ変わる。
//! 参照: `_doc/設計/エディターの部品の型の実装の設計.md`「持ち主」。

use blitz_chunk_editing_core::世界のファイルの読み込みError;
use blitz_chunk_editing_view::チャンク編集のパネル;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::ファイルの操作Result;

use super::部品が求める後始末def::部品が求める後始末Command;
use crate::ファイルの変更の種類def::ファイルの変更Kind;
use crate::再生の層def::再生の停止の答え;

/// 部品が求める後始末Listとは、部品の操作の結果1つを受けてエディターが続けて行う後始末の命令を、行う順に並べたもののことである。何もしないなら空である。
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct 部品が求める後始末List {
    命令list: Vec<部品が求める後始末Command>,
}

impl M不変Data for 部品が求める後始末List {}
impl MValueObject for 部品が求める後始末List {}

impl 部品が求める後始末List {
    /// 絵が変わるなら、絵を変える出来事を知らせる並び。変わらないなら空。
    pub(super) fn from絵が変わるか(絵が変わる: bool) -> Self {
        絵が変わる.then_some(部品が求める後始末Command::絵を変える出来事を知らせる).into_iter().collect()
    }

    /// 世界のファイルの操作の結果と、その結果を帯へ出したら帯が変わったかから作る。開いたなら宛先の文書を世界のファイルへ戻し(説明書「2.10 操作中のパネル」)、帯が変わったら絵を変える出来事を知らせ、ファイルの変更の種類で表示を揃える。
    pub(super) fn fromファイルの操作の結果(結果: &ファイルの操作Result<世界のファイルの読み込みError>, 帯が変わったか: bool) -> Self {
        let 宛先を戻す = matches!(結果, ファイルの操作Result::ファイルを開いた).then_some(部品が求める後始末Command::宛先を世界のファイルへ戻す);
        let 絵 = 帯が変わったか.then_some(部品が求める後始末Command::絵を変える出来事を知らせる);
        宛先を戻す.into_iter().chain(絵).chain([部品が求める後始末Command::表示を揃える(ファイルの変更Kind::fromファイルの操作の結果(結果))]).collect()
    }

    /// 再生の層の停止の答えから作る。止めたなら、編集中のチャンク(パネルが選んでいるチャンク)の座標を保って編集の地面と散布を載せ直す(`from地面を載せ直す`)。止めていなければ空。
    pub(super) fn from再生の停止の答え(停止の答え: 再生の停止の答え, パネル: &チャンク編集のパネル) -> Self {
        match 停止の答え {
            再生の停止の答え::止めていない => Self::default(),
            再生の停止の答え::止めた => Self::from地面を載せ直す(パネル),
        }
    }

    /// 再生のあいだ閉じていた編集の地面と散布を、パネルが選んでいる編集中のチャンクの座標を保って、開いているファイルのまま載せ直す並び。再生を止めたときと、遊ぶ世界を作れなかったときに使う(設計の3.3)。
    pub(super) fn from地面を載せ直す(パネル: &チャンク編集のパネル) -> Self {
        let 座標 = パネル.編集中のチャンク().map(|選んだ| 選んだ.チャンク座標());
        [部品が求める後始末Command::表示を揃える(ファイルの変更Kind::再生を止めて地面を載せ直した(座標))].into_iter().collect()
    }
}

impl FromIterator<部品が求める後始末Command> for 部品が求める後始末List {
    fn from_iter<並び: IntoIterator<Item = 部品が求める後始末Command>>(命令の列: 並び) -> Self {
        Self {
            命令list: 命令の列.into_iter().collect(),
        }
    }
}

impl IntoIterator for 部品が求める後始末List {
    type Item = 部品が求める後始末Command;
    type IntoIter = std::vec::IntoIter<部品が求める後始末Command>;

    fn into_iter(self) -> Self::IntoIter {
        self.命令list.into_iter()
    }
}
