//! @explain 読み戻し画像2枚のバイト比較と結果表示。
//! 担当する工程: 画像の対と求める向き(一致か不一致か)を受け取り、合否と差分の内訳を持つ判定結果を返す。

use std::process::ExitCode;

use crate::acceptance::読み戻し画像;

/// @purpose 2枚がどう違うか。寸法やバイト長が違う場合は画素の差分を数えられないため、判別共用体で分ける。
enum 比較 {
    形が違う(String),
    差分あり { 件数: usize, 先頭: usize },
    完全一致,
}

/// @purpose 合格の説明と不合格の理由はどちらも表示するが、終了コードへの寄与が逆になるため判別共用体で持つ。
enum 合否 {
    合格(String),
    不合格(String),
}

pub(super) struct 判定結果 {
    名前: &'static str,
    合否: 合否,
}

impl 判定結果 {
    pub(super) fn from合格の説明(名前: &'static str, 説明: String) -> Self {
        Self { 名前, 合否: 合否::合格(説明) }
    }

    pub(super) fn from不合格の理由(名前: &'static str, 理由: String) -> Self {
        Self { 名前, 合否: 合否::不合格(理由) }
    }
}

fn 比較する(左: &読み戻し画像, 右: &読み戻し画像) -> 比較 {
    if !左.寸法が同じか(右) {
        return 比較::形が違う(format!("寸法が違う: {} と {}", 左.寸法の文字列(), 右.寸法の文字列()));
    }
    let 差分一覧: Vec<usize> = 左.バイト列().iter().zip(右.バイト列().iter()).enumerate().filter_map(|(添字, (左値, 右値))| (左値 != 右値).then_some(添字)).collect();
    match 差分一覧.first() {
        None => 比較::完全一致,
        Some(先頭) => 比較::差分あり { 件数: 差分一覧.len(), 先頭: *先頭 },
    }
}

/// @explain バイト一致を求める判定。原点移動不変性そのものを測る。
pub(super) fn calc一致(名前: &'static str, 左: &読み戻し画像, 右: &読み戻し画像) -> 判定結果 {
    let 合否 = match 比較する(左, 右) {
        比較::完全一致 => 合否::合格("バイト一致".to_string()),
        比較::形が違う(理由) => 合否::不合格(理由),
        比較::差分あり { 件数, 先頭 } => 合否::不合格(format!("差分バイト数{件数}件、最初の差分はバイト{先頭}")),
    };
    判定結果 { 名前, 合否 }
}

pub(super) fn print合否の一覧(判定一覧: &[判定結果]) -> ExitCode {
    let mut 全て合格 = true;
    for 判定 in 判定一覧 {
        match &判定.合否 {
            合否::合格(説明) => println!("[xtask] 合格: {} — {説明}", 判定.名前),
            合否::不合格(理由) => {
                eprintln!("[xtask] 不合格: {} — {理由}", 判定.名前);
                全て合格 = false;
            }
        }
    }
    if 全て合格 {
        println!("[xtask] origin-invariance成功: 原点移動前後の静止画像と微小移動画像が一致し、標識の移動画素量も一致した");
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
