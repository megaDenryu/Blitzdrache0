//! 場面の条件を解く工程: 読めた人物の全部の場面の条件を、進行の定義の番号へ解く。
//!
//! 解けない名前と逆向きの章の範囲は、人物のフォルダーの問題として全部並べる。解けた条件は、人物ごと・場面ごとに、人物定義と同じ順で返す。

use blitz_progress::解いた進行の条件;

use super::読み込み中の人物のフォルダー;
use crate::人物のフォルダーの問題;

impl 読み込み中の人物のフォルダー {
    // 進行の定義が読めていなければ、検査しない(読めない問題は並べ済みである)。人物のファイルは識別子とファイルのパスの昇順に並べ終えているので、問題はその順に並ぶ。
    pub(super) fn solve場面の条件(&self) -> (Vec<人物のフォルダーの問題>, Vec<Vec<解いた進行の条件>>) {
        let Some(定義) = &self.進行の定義 else {
            return (Vec::new(), Vec::new());
        };
        let mut 問題list = Vec::new();
        let mut 条件listのlist = Vec::new();
        for ファイル in &self.人物のファイルlist {
            let mut 条件list = Vec::new();
            for (位置, 場面) in ファイル.読んだ人物定義().定義().rpgの会話().場面list().iter().enumerate() {
                match 場面.条件().try_解く(定義) {
                    Ok(解いた条件) => 条件list.push(解いた条件),
                    Err(誤りlist) => 問題list.extend(誤りlist.into_iter().map(|誤り| 人物のフォルダーの問題::場面の条件が進行の定義に合わない {
                        ファイル: ファイル.ファイル().clone(),
                        識別子: ファイル.識別子().clone(),
                        場面番号: 位置 + 1,
                        誤り,
                    })),
                }
            }
            条件listのlist.push(条件list);
        }
        (問題list, 条件listのlist)
    }
}
