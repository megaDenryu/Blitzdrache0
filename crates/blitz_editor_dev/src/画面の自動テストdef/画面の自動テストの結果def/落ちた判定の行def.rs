//! @explain @purpose @see 落ちた判定の行: 画面の自動テストが不合格のとき、どの判定が落ちたかを、判定の名前と測った値としきい値で1行ずつ書く工程。
//! 切り出した根拠は、呼び出し連鎖の中の独立した工程であること(`.claude/規約/分割.md`「切り出しの根拠義務」の5)である。受け取るものは結果と検証層の指摘の件数であり、返すものは落ちた判定の報告の行である。型の状態を進めず、入力から行を返す1つの計算だけを行う。
//! 判定の式としきい値は、合否を決める `合格したか` と各判定の型が持つ。この工程は、それらと同じ式で落ちた判定を選び、書き方だけを持つ。

use blitz_editor::起動の入口::開発用の起動の結果;

use super::super::通しの自動テストdef::通しの自動テストの観測結果;
use super::画面の自動テストの観測結果;
use super::落ち着くまでの表記;

impl 画面の自動テストの観測結果 {
    /// @explain @contract 落ちた判定の報告の行。落ちた判定が無ければ空である。合格したときは、報告の行へ足さない。
    pub(super) fn 落ちた判定の行list(&self, 検証層の指摘件数: u64) -> Vec<String> {
        if self.合格したか(検証層の指摘件数) {
            return Vec::new();
        }
        let mut 行list = self.画素の判定の落ちた行list();
        行list.extend(self.自動露出の落ちた行list());
        行list.extend(self.自動テストの落ちた行list());
        if 検証層の指摘件数 != 0 {
            行list.push(format!("[blitz_editor] 不合格の判定: 検証層のエラー・警告合計件数 {検証層の指摘件数} が0でない"));
        }
        行list
    }

    // @explain 画素の判定が落ちた区域の行。最後の描画で提示画像を読み戻さなかったときは、その旨の1行である。
    fn 画素の判定の落ちた行list(&self) -> Vec<String> {
        match self.画素の判定 {
            Some(判定) => 判定.落ちた判定の行list(),
            None => vec!["[blitz_editor] 不合格の判定: 画素 最後の描画でシーンビューの矩形が無く、提示画像を読み戻さなかった".to_string()],
        }
    }

    // @explain 自動露出が起動から落ち着かなかったか、カメラを倒してから収束を待つ時間のうちに落ち着かなかったときの行。
    fn 自動露出の落ちた行list(&self) -> Vec<String> {
        let mut 行list = Vec::new();
        if self.起動から落ち着くまでの経過.is_none() {
            行list.push(format!("[blitz_editor] 不合格の判定: 自動露出 起動から落ち着くまで {}", 落ち着くまでの表記(None)));
        }
        match self.カメラを倒してから落ち着くまでの経過 {
            None => 行list.push(format!("[blitz_editor] 不合格の判定: 自動露出 カメラを倒してから落ち着くまで {}", 落ち着くまでの表記(None))),
            Some(まで) if まで.経過時間() > self.収束を待つ時間 => 行list.push(format!(
                "[blitz_editor] 不合格の判定: 自動露出 カメラを倒してから落ち着くまで {} が収束を待つ時間 {:.1}秒を超えた",
                落ち着くまでの表記(Some(まで)),
                self.収束を待つ時間.as_secs_f32()
            )),
            Some(_) => {}
        }
        行list
    }

    // @explain 通しの自動テスト・性能の要求の自動テスト・シーンビュー4つの自動テストと、描画の途中の観測のうち、通らなかったものの行。食い違いの説明は、同じ名前で始まる上の報告の行にある。
    fn 自動テストの落ちた行list(&self) -> Vec<String> {
        let mut 行list = Vec::new();
        if self.通しの自動テスト != 通しの自動テストの観測結果::通った {
            行list.push("[blitz_editor] 不合格の判定: 通しの自動テスト(食い違いの説明は上の通しの自動テストの行)".to_string());
        }
        行list.extend(
            self.性能の要求
                .通らなかった自動テストの名前list()
                .into_iter()
                .map(|名前| format!("[blitz_editor] 不合格の判定: 性能の要求の自動テストの{名前}(説明は上の同じ名前の行)")),
        );
        if !self.シーンビュー4つ.合格したか() {
            行list.push("[blitz_editor] 不合格の判定: シーンビュー4つの自動テスト(食い違いの説明は上のシーンビュー4つの行)".to_string());
        }
        if self.最初に起きた観測error.is_some() {
            行list.push("[blitz_editor] 不合格の判定: 描画の途中の観測が失敗した(理由は上の行)".to_string());
        }
        行list
    }
}
