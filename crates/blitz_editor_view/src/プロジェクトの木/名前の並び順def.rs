//! @explain @see @purpose @external 名前の並び順: 木の中で、同じフォルダーの下の項目を並べるときの2つの名前の比べ方。数字の並びを数として比べ、それ以外は大文字と小文字を区別しない文字の順にする(説明書「2.19 エクスプローラーのパネル」)。
//! ブラウザの日本語の照合順とは、漢字の並びが違うことがある。照合のライブラリを足さないためである。

use std::cmp::Ordering;

/// @explain 2つの名前を並び順で比べる。先頭から、数字の連なり1つか文字1つずつを取り出して比べ、全部同じなら塊の少ない方を先にし、それも同じなら文字の順で決める。数として同じで桁数だけが違う連なりは、桁数が少ない方を先にする。
pub(super) fn 名前を比べる(左: &str, 右: &str) -> Ordering {
    let 左の塊list = 塊に分ける(左);
    let 右の塊list = 塊に分ける(右);
    for (左の塊, 右の塊) in 左の塊list.iter().zip(右の塊list.iter()) {
        let 結果 = 塊を比べる(左の塊, 右の塊);
        if 結果 != Ordering::Equal {
            return 結果;
        }
    }
    左の塊list.len().cmp(&右の塊list.len()).then_with(|| 左.cmp(右))
}

// @explain 数字の連なり1つか、数字でない文字1つ。
fn 塊に分ける(名前: &str) -> Vec<String> {
    let mut 塊list: Vec<String> = Vec::new();
    let mut 数字の連なり = String::new();
    for 文字 in 名前.chars() {
        if 文字.is_ascii_digit() {
            数字の連なり.push(文字);
        } else {
            if !数字の連なり.is_empty() {
                塊list.push(std::mem::take(&mut 数字の連なり));
            }
            塊list.push(文字.to_lowercase().collect());
        }
    }
    if !数字の連なり.is_empty() {
        塊list.push(数字の連なり);
    }
    塊list
}

// @explain 両方が数字の連なりなら、先頭の0を除いた桁数と、桁数が同じなら文字の順で比べる。それ以外は文字の順で比べる。
fn 塊を比べる(左: &str, 右: &str) -> Ordering {
    let 左は数字か = 左.chars().all(|文字| 文字.is_ascii_digit());
    let 右は数字か = 右.chars().all(|文字| 文字.is_ascii_digit());
    if 左は数字か && 右は数字か {
        let 左の数 = 左.trim_start_matches('0');
        let 右の数 = 右.trim_start_matches('0');
        return 左の数.len().cmp(&右の数.len()).then_with(|| 左の数.cmp(右の数));
    }
    左.cmp(右)
}
