//! @explain 名前の直し: glTF に書かれた名前(または名前が無いときの代わりの名前)を、名前の型の規則(空でない・文字数の上限・制御文字を含まない)を満たす名前にする。
//! 文字数の上限は、名前の型が作るのを断ったときのエラー(`長すぎる`)から読み、ここへ書き写さない。

use blitz_model_editing_core::利用者が付ける名前の生成Error;

// @explain 名前を作る関数の型。ゲームオブジェクト・形・材質・画像の名前の `try_from文字列` が、この型に当たる。
type 名前を作る関数<T> = fn(&str) -> Result<T, 利用者が付ける名前の生成Error>;

/// @explain 元の名前を規則に合わせて名前にする。元の名前が無ければ代わりの名前で作る。直したときは、直す前の名前を一緒に返す。
/// 直し方は、制御文字を除き、空になれば代わりの名前にし、長すぎれば上限の文字数に切る。
pub(crate) fn try_規則に合わせて作る<T>(元の名前: Option<&str>, 代わりの名前: &str, 作る: 名前を作る関数<T>) -> Result<(T, Option<String>), 利用者が付ける名前の生成Error> {
    let Some(元) = 元の名前 else {
        return 作る(代わりの名前).map(|名前| (名前, None));
    };
    if let Ok(名前) = 作る(元) {
        return Ok((名前, None));
    }
    let 制御文字を除いた文字列: String = 元.chars().filter(|文字| !文字.is_control()).collect();
    let 直した文字列 = if 制御文字を除いた文字列.is_empty() { 代わりの名前.to_owned() } else { 制御文字を除いた文字列 };
    let 直した名前 = match 作る(&直した文字列) {
        Ok(名前) => 名前,
        Err(利用者が付ける名前の生成Error::長すぎる { 上限, .. }) => 作る(&直した文字列.chars().take(上限).collect::<String>())?,
        Err(理由) => return Err(理由),
    };
    Ok((直した名前, Some(元.to_owned())))
}
