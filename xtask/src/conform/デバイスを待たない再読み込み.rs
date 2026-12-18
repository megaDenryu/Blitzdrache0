//! @contract @purpose @explain @see シーンの差し替えの経路がGPUの全作業完了待ちを使っていないことの検査。受け取るのは無し(対象のファイルと語がここにある)、
//! 返すのは待ちを呼んでいる行の違反一覧である。
//!
//! 材質は完全に構築した資源表世代を公開してから旧世代をフェンス通過後に退役させ、ジオメトリは描画束の解除予約と同じ
//! 破棄待ちの規律で解放するため、差し替えで進行中のフレームを止める必要がない。待ちを1行足すだけで元へ戻ってしまい、
//! 絵は同じに見えるため、不在を機械的に守る
//! (参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「段階導入」の段4bの検収ゲート(v))。
//!
//! 経路は、出どころを名指したレンダラーの公開の入口`try_setシーン`と、入口が委ねる描画束一覧の差し替えの2か所にまたがる。どちらへ待ちを
//! 足しても元へ戻るため、両方を見る。入口のファイルには描画の見送り中だけ待ってよい別の関数があるため、入口は関数の本体だけを見る。

use super::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use std::path::{Path, PathBuf};

use super::error::規約検査Error;
use super::violation::違反;

pub(crate) struct 検査の対象 {
    pub(crate) ファイル: &'static str,
    pub(crate) 範囲: 検査の範囲,
}

pub(crate) enum 検査の範囲 {
    関数の本体(&'static str), // 関数の宣言の行に現れる`fn 名前(`の名前
}

const 対象一覧: [検査の対象; 2] = [
    検査の対象 {
        ファイル: "crates/blitz_render/src/renderer/出どころを名指したレンダラーdef.rs",
        範囲: 検査の範囲::関数の本体("try_setシーン"),
    },
    検査の対象 {
        ファイル: "crates/blitz_render/src/renderer/描画束一覧def/描画束の出し入れ.rs",
        範囲: 検査の範囲::関数の本体("try_描画束を差し替える"),
    },
];

/// @contract @explain 禁じる呼び出し。エンジンの語彙とashの関数名の両方を見る。
const 待ちの語一覧: [&str; 2] = ["gpuの全作業完了を待つ()", "device_wait_idle"];

pub fn try_シーン差し替えのgpu全作業完了待ちを検査する(読み手: &リポジトリの中のソースの読み手) -> Result<Vec<違反>, 規約検査Error> {
    let mut 違反一覧 = Vec::new();
    for 対象 in &対象一覧 {
        let 内容 = 読み手.try_読む(Path::new(対象.ファイル))?;
        違反一覧.extend(対象.検査する(&内容));
    }
    Ok(違反一覧)
}

impl 検査の対象 {
    pub(crate) fn 検査する(&self, 内容: &str) -> Vec<違反> {
        let パス = PathBuf::from(self.ファイル);
        let 行一覧: Vec<(usize, &str)> = 内容.lines().enumerate().collect();
        let 見る行一覧 = match self.範囲 {
            検査の範囲::関数の本体(関数名) => match 関数の本体の行一覧(&行一覧, 関数名) {
                Some(本体) => 本体,
                // @purpose 見つからない関数を黙って読み飛ばすと、改名した日から入口が検査の外になったまま通るため、違反にする。
                None => return vec![違反::ファイル単位(パス, format!("シーンの差し替えの入口の関数 {関数名} が見つからない。改名したならこの検査の対象を直す"))],
            },
        };
        待ちを呼んでいる行の違反一覧(&パス, 見る行一覧)
    }
}

/// @explain `fn 関数名(`の行から、波括弧の深さが0へ戻る行までの行。
fn 関数の本体の行一覧<'a, 'b>(行一覧: &'a [(usize, &'b str)], 関数名: &str) -> Option<&'a [(usize, &'b str)]> {
    let 宣言 = format!("fn {関数名}(");
    let 開始 = 行一覧.iter().position(|(_, 行)| 行.contains(&宣言))?;
    let mut 深さ: i64 = 0;
    for (位置, (_, 行)) in 行一覧.iter().enumerate().skip(開始) {
        深さ += i64::try_from(行.matches('{').count()).ok()? - i64::try_from(行.matches('}').count()).ok()?;
        if 深さ <= 0 && 行.contains('}') {
            return 行一覧.get(開始..=位置);
        }
    }
    None
}

fn 待ちを呼んでいる行の違反一覧(パス: &Path, 行一覧: &[(usize, &str)]) -> Vec<違反> {
    let mut 違反一覧 = Vec::new();
    for (行番号, 行) in 行一覧 {
        // @purpose コメント行を外すのは、なぜ待たないのかをその場に書いた説明が違反にならないようにするためである。
        if 行.trim_start().starts_with("//") {
            continue;
        }
        for 語 in 待ちの語一覧 {
            if 行.contains(語) {
                違反一覧.push(違反::行単位(PathBuf::from(パス), 行番号 + 1, format!("シーンの差し替えがGPUの全作業完了待ち({語})を呼んでいる")));
            }
        }
    }
    違反一覧
}
