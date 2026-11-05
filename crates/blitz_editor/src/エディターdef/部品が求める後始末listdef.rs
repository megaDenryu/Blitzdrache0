//! 部品が求める後始末List: 部品の操作の結果1つから変えた、エディターが続けて行う後始末の命令の並び。並びの順に行う。
//! 部品の結果の型(道具の操作の結果・帯へ知らせたファイルの操作の結果・タイムラインのパネルの変更を当てた結果・再生の層の停止の答え)からこの並びを作る関数は、すべてこの型が持つ。部品の結果の型は、ファイルを変えた種類・宛先にする文書・帯へ出す知らせのような意味だけを持ち、宛先の文書を戻す規則と再描画の予定へ知らせる規則はこのファイルに集める。
//! 参照: `_doc/設計/エディターの部品の型の実装の設計.md`「持ち主」。

use blitz_chunk_editing_view::チャンク編集のパネル;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::ファイルの操作Result;

use super::パネルの層::タイムラインのパネルの変更を当てたResult;
use super::世界のファイルの編集def::帯へ知らせたファイルの操作Result;
use super::道具の層::道具の操作Result;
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

    /// 道具の操作の結果から作る。絵が変わるなら絵を変える出来事を知らせる。ファイルを変えたなら、宛先の文書を世界のファイルへ戻し(説明書「2.10」の編集の道具を使ったときの規則)、変更の種類で表示を揃え、続ける操作があれば行ってから、絵を変える出来事を知らせる。題名は、続く描画の終わりに揃う。
    pub(super) fn from道具の操作の結果(結果: 道具の操作Result) -> Self {
        let (変更の種類, 続ける操作) = match 結果 {
            道具の操作Result::絵は変わらない => return Self::default(),
            道具の操作Result::絵が変わる => return Self::from絵が変わるか(true),
            道具の操作Result::ファイルを変えた(変更の種類) => (変更の種類, None),
            道具の操作Result::ファイルを変えて続ける(変更の種類, 続ける操作) => (変更の種類, Some(続ける操作)),
        };
        [部品が求める後始末Command::宛先を世界のファイルへ戻す, 部品が求める後始末Command::表示を揃える(変更の種類)]
            .into_iter()
            .chain(続ける操作.map(部品が求める後始末Command::適用の後に続ける操作を行う))
            .chain([部品が求める後始末Command::絵を変える出来事を知らせる])
            .collect()
    }

    /// 世界のファイルの操作を行って帯へ知らせた結果から作る。開いたなら宛先の文書を世界のファイルへ戻し(説明書「2.10 操作中のパネル」)、帯が変わったら絵を変える出来事を知らせ、ファイルの変更の種類で表示を揃える。
    pub(super) fn from帯へ知らせたファイルの操作の結果(知らせた: &帯へ知らせたファイルの操作Result) -> Self {
        let 結果 = 知らせた.結果();
        let 宛先を戻す = matches!(結果, ファイルの操作Result::ファイルを開いた).then_some(部品が求める後始末Command::宛先を世界のファイルへ戻す);
        let 絵 = 知らせた.帯が変わったか().then_some(部品が求める後始末Command::絵を変える出来事を知らせる);
        宛先を戻す.into_iter().chain(絵).chain([部品が求める後始末Command::表示を揃える(ファイルの変更Kind::fromファイルの操作の結果(結果))]).collect()
    }

    /// タイムラインのパネルの変更を当てた結果から作る。出た順に知らせを帯へ出し、パネルが映す文書が別の文書へ替わったならその文書を宛先の文書にする(説明書「2.10 操作中のパネル」の「パネルが映しているタイムライン」が新しい文書になるため)。描画を求めるかは、結果の側から再描画の要求として読む(`タイムラインのパネルの変更を当てたResult::求める再描画`)。
    pub(super) fn fromタイムラインのパネルの変更を当てた結果(当てた: &タイムラインのパネルの変更を当てたResult) -> Self {
        let 宛先 = 当てた.宛先にする文書().map(部品が求める後始末Command::宛先を置き場の文書にする);
        当てた.知らせlist().iter().cloned().map(部品が求める後始末Command::帯へ知らせる).chain(宛先).collect()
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
            命令list: 命令の列.into_iter().collect()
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
