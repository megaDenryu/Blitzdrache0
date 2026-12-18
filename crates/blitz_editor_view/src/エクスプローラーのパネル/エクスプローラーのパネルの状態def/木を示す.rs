//! @explain 選びを木へ戻して目的の行を示し、作成直後はその行で名前を付ける。

use super::super::エクスプローラーのパネルの木::{パネルの木を組む, 案内の行を組む};
use super::super::行の材料def::行の材料;
use super::super::行を示す手順def::行を示す手順;
use super::{エクスプローラーのパネルの変更, エクスプローラーのパネルの求め, エクスプローラーのパネルの状態, 行の作業};
use crate::プロジェクトの木::木の組み方;
use sengen_egui::{ノード, 付け足せる};

impl エクスプローラーのパネルの状態 {
    /// @explain @coupled プロジェクトの中の項目の行を示す。親のフォルダーを開き、行を選び、絞り込みの文字で行が隠れるなら絞り込みを消す。編集中のタブは替えない。中身にまだ行が無いときは、中身を読み直す求めを積み、読み直した中身を受けたときに示す(層6がパネルを開いて中身を読む)。
    pub fn 示す(&mut self, 表記: String) {
        self.示すか入力する(表記, false);
    }

    pub(super) fn 示すか入力する(&mut self, 表記: String, 名前を付けるか: bool) {
        self.取り直したら示す行 = None;
        self.作業 = None;
        if self.行を示す(&表記, 名前を付けるか) {
            return;
        }
        self.取り直したら示す行 = Some((表記, 名前を付けるか));
        self.求めlist.push(エクスプローラーのパネルの求め::中身を読み直す);
    }

    // @explain @contract 中身にその表記の行があれば示して真を返す。無ければ何も変えず偽を返す。
    pub(super) fn 行を示す(&mut self, 表記: &str, 名前を付けるか: bool) -> bool {
        let Some(中身) = &self.中身 else {
            return false;
        };
        let Some(手順) = 行を示す手順::find行を示す(表記, 中身, &self.絞り込み) else {
            return false;
        };
        self.表示.木へ戻る();
        self.開いているフォルダーset.extend(手順.開くフォルダーlist().iter().cloned());
        if 手順.絞り込みを消すか() {
            self.絞り込み.clear();
        }
        self.選んでいる表記 = Some(手順.行の表記().to_owned());
        self.作業 = None;
        self.作った行に合わせるか = 名前を付けるか;
        if 名前を付けるか {
            self.作業を始める(表記.to_owned(), 行の作業::名前を付ける);
        }
        true
    }

    /// @contract 再生中は読み取りだけにする。
    pub(crate) fn 木を組む(&self, 編集できるか: bool) -> ノード<エクスプローラーのパネルの変更> {
        if let Some(一覧の木) = self.表示.参照元の一覧の木を組む() {
            return 一覧の木;
        }
        let mut 行list = self
            .中身
            .as_ref()
            .map_or_else(Vec::new, |中身| 木の組み方::new(中身.フォルダーlist(), 中身.ファイルlist(), &self.開いているフォルダーset, &self.絞り込み).見えている行list());
        let 名前を付ける対象 = match &self.作業 {
            Some(行の作業::名前を付ける(対象)) => Some(対象),
            Some(行の作業::消すか確かめる(対象)) => return super::super::名前の欄と削除の確認::消すか確かめる欄(対象),
            None => None,
        };
        let 材料 = 行の材料 {
            選んでいる表記: self.選んでいる表記.as_deref(),
            種類list: self.種類list.as_ref(),
            編集できるか,
            運搬: &self.入力.運搬,
            プレハブを運んでいるか: self.入力.プレハブを運んでいるか,
            開いているファイルの表記set: &self.開いているファイルの表記set,
            名前を付ける対象,
        };
        // @explain @contract 新規時の最初の描画だけ、名前の欄までを測って末尾に合わせる。
        // 次の描画からは同じスクロール位置のまま残りの行も出す。
        let 合わせるか = self.入力.作った行まで && 名前を付ける対象.is_some();
        if 合わせるか && let Some(番号) = 行list.iter().position(|行| Some(&行.位置の表記()) == self.選んでいる表記.as_ref()) {
            行list.truncate(番号 + 1);
        }
        let mut 行の列 = 案内の行を組む(self.中身.is_some(), &self.絞り込み, 行list.is_empty());
        行の列.extend(行list.iter().flat_map(|行| 材料.行を組む(行)));
        let 領域 = sengen_egui::縦スクロール(format!("エクスプローラーの木 {}", self.入力.スクロールの番号), 行の列);
        let 領域 = if 合わせるか { 領域.末尾追従() } else { 領域 };
        パネルの木を組む(self.プロジェクトの名前.as_ref(), &self.絞り込み, 材料.直下の行(), 領域.矩形を記録する(&self.入力.運搬.木の範囲))
    }
}
