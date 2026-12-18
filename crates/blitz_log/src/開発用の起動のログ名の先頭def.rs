use blitz_file::ファイル名;

use crate::ログの起動Kind;

// @contract @explain 利用を終えた先頭だけを登録する。登録した先頭のログは、次にログを作れた起動で消す。
pub(crate) const 廃止した開発用のログ名の先頭LIST: &[&str] = &[];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 開発用の起動のログ名の先頭(&'static str);

impl 開発用の起動のログ名の先頭 {
    /// @contract 定数から作る。ファイル名の規則を破るか、製品または廃止した先頭と重なる文字列を渡すと、定数の評価ではコンパイルが止まり、実行時の呼び出しでは panic する。
    pub const fn from定数(先頭の文字列: &'static str) -> Self {
        // @purpose 定数から作ったファイル名は文字列を借りているので、ここで破棄を省いても解放する資源はない。
        std::mem::forget(ファイル名::new(先頭の文字列));
        assert!(!ログ名の先頭を含むか(ログの起動Kind::製品のログ名の先頭LIST, 先頭の文字列), "開発用と製品のログ名の先頭が同じである");
        assert!(!ログ名の先頭を含むか(廃止した開発用のログ名の先頭LIST, 先頭の文字列), "廃止した開発用のログ名の先頭を使っている");
        Self(先頭の文字列)
    }

    pub(crate) const fn 文字列(self) -> &'static str {
        self.0
    }
}

const fn ログ名の先頭を含むか(先頭list: &[&str], 先頭: &str) -> bool {
    let 先頭 = 先頭.as_bytes();
    let mut 番号 = 0;
    while 番号 < 先頭list.len() {
        let 候補 = 先頭list[番号].as_bytes();
        if 候補.len() == 先頭.len() {
            let mut 位置 = 0;
            while 位置 < 先頭.len() && 先頭[位置] == 候補[位置] {
                位置 += 1;
            }
            if 位置 == 先頭.len() {
                return true;
            }
        }
        番号 += 1;
    }
    false
}
