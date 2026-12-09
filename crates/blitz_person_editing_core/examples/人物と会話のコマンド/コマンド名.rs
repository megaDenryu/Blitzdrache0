//! コマンド名: 人物と会話のコマンドの4つの名前と、名前ごとの受け付ける引数と使い方の1行。コマンドの名前の文字列は、このファイルだけが持つ。

/// コマンド名とは、この入口が走らせる4つのコマンドのどれかを表す選択肢のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum コマンド名 {
    検査,
    判定,
    場面の表,
    台詞の一覧,
}

impl コマンド名 {
    pub(super) const 全部: [Self; 4] = [Self::検査, Self::判定, Self::場面の表, Self::台詞の一覧];

    /// コマンドを走らせるときに書く名前。
    pub(super) fn 文字列(&self) -> &'static str {
        match self {
            Self::検査 => "check-people",
            Self::判定 => "judge-scenes",
            Self::場面の表 => "scene-table",
            Self::台詞の一覧 => "list-dialogue",
        }
    }

    /// 文字列が指すコマンド名を探す。どのコマンドの名前とも違えば None を返す。
    pub(super) fn find文字列(文字列: &str) -> Option<Self> {
        Self::全部.into_iter().find(|名前| 名前.文字列() == 文字列)
    }

    /// このコマンドが受け付ける、値を伴う引数の名前。`--json` は全部のコマンドが受け付けるので含めない。
    pub(super) fn 受け付ける引数名list(&self) -> &'static [&'static str] {
        match self {
            Self::検査 => &["--project"],
            Self::判定 => &["--project", "--chapter", "--time", "--person"],
            Self::場面の表 | Self::台詞の一覧 => &["--project", "--person"],
        }
    }

    /// 使い方の1行のうち、コマンドの名前の後に続く、引数と説明の部分。
    pub(super) fn 引数と説明(&self) -> &'static str {
        match self {
            Self::検査 => "--project <フォルダー> [--json]  人物のフォルダーと進行の定義を読んで検査し、問題を全部並べる。問題が無ければ、章と時間帯の名前・人物の件数・全員の警告を出す",
            Self::判定 => "--project <フォルダー> --chapter <章の名前> --time <時間帯の名前> [--person <キャラのID>] [--json]  章と時間帯で当たる場面と、話しかけられるか・1回目と2回目に出る会話を人物ごとに出す",
            Self::場面の表 => "--project <フォルダー> [--person <キャラのID>] [--json]  人物ごとに、章と時間帯の全部の組の判定と、合った場面と居場所と様子の表を出す",
            Self::台詞の一覧 => "--project <フォルダー> [--person <キャラのID>] [--json]  人物ごと・場面ごとの会話の行と台詞の識別子を出す",
        }
    }
}
