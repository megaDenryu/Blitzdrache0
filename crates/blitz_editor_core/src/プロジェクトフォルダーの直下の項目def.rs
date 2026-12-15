//! プロジェクトフォルダーの直下の項目の表: エディターとゲームのビルドが名前で頼る、プロジェクトフォルダー直下の物を、1行に1つずつ並べた表。直下の名前の正本はこの表だけであり、各クレートのパスの木の宣言は、名前を文字で書かずに、ここの `const fn` を括弧の式で読む。
//! 直下に新しい名前を置くときは、この表に行を足す。直下の項目の中に何を置くかは、その中身の形を定義するクレートのパスの木が持つ。
//! 参照: `_doc/設計/ブリッツランチャーの設計.md` の「プロジェクトの中身の決まり」、`.claude/規約/コード/依存とパス.md` の「パスの宣言」。

use blitz_design::{MValueObject, M不変Data};

/// 直下の項目の形Kindとは、直下の項目が、ファイルかフォルダーかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 直下の項目の形Kind {
    /// 1つのファイル。
    ファイル,
    /// 中に物を置くフォルダー。
    フォルダー,
}

impl M不変Data for 直下の項目の形Kind {}
impl MValueObject for 直下の項目の形Kind {}

/// プロジェクトフォルダーの直下の項目とは、プロジェクトフォルダーの直下に、エディターとゲームのビルドが名前で頼る物の1つのことである。設定のフォルダーはまだ作っていないので、行を持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum プロジェクトフォルダーの直下の項目 {
    /// プロジェクトであることを示すファイル。
    目印,
    /// エディターが再生成できる物だけを入れるフォルダー。
    作業フォルダー,
    /// Git が使うフォルダー。
    Gitのフォルダー,
    /// 自動保存を使う起動が排他に開くファイル。
    ロック,
    /// 実行中のエディターの連絡先のファイル。
    連絡先,
    /// ランチャーが作る、素材を勧めるフォルダー。
    素材のフォルダー,
    /// 素材を Git LFS で追跡する設定のファイル。
    Gitattributesのファイル,
    /// エディターが作る一時の物を Git の管理から外すファイル。
    Gitignoreのファイル,
    /// 人物定義のフォルダー。
    人物のフォルダー,
    /// 声のフォルダー。
    声のフォルダー,
    /// 進行の定義のフォルダー。
    進行のフォルダー,
}

impl M不変Data for プロジェクトフォルダーの直下の項目 {}
impl MValueObject for プロジェクトフォルダーの直下の項目 {}

// 表の1行が答える4つの値。行の書き方を1か所に集める。
struct 行 {
    名前: &'static str,
    形: 直下の項目の形Kind,
    gitから外すか: bool,
    エクスプローラーに出すか: bool,
}

impl プロジェクトフォルダーの直下の項目 {
    /// 表の全部の行。
    pub const 全部: [Self; 11] = [
        Self::目印,
        Self::作業フォルダー,
        Self::Gitのフォルダー,
        Self::ロック,
        Self::連絡先,
        Self::素材のフォルダー,
        Self::Gitattributesのファイル,
        Self::Gitignoreのファイル,
        Self::人物のフォルダー,
        Self::声のフォルダー,
        Self::進行のフォルダー,
    ];

    /// プロジェクトフォルダー直下での名前。パスの木の宣言が括弧の式で読む。
    pub const fn 名前(self) -> &'static str {
        self.行().名前
    }

    /// ファイルかフォルダーか。
    pub const fn 形(self) -> 直下の項目の形Kind {
        self.行().形
    }

    /// Git の管理から外すか。外す物は、新しいプロジェクトの `.gitignore` に行を書く。
    pub const fn gitから外すか(self) -> bool {
        self.行().gitから外すか
    }

    /// エクスプローラーの木に出すか。出さないのは、名前が `.` で始まる物と、エディターが読み書きする内部の物である目印である。
    pub const fn エクスプローラーに出すか(self) -> bool {
        self.行().エクスプローラーに出すか
    }

    /// `.gitignore` に書く行。Git の管理から外さない物は None を返す。フォルダーは名前の後ろに斜線を付け、ファイルは直下だけに当たるよう名前の前に斜線を付ける。
    pub fn gitから外す行(self) -> Option<String> {
        match (self.gitから外すか(), self.形()) {
            (false, _) => None,
            (true, 直下の項目の形Kind::フォルダー) => Some(format!("{}/", self.名前())),
            (true, 直下の項目の形Kind::ファイル) => Some(format!("/{}", self.名前())),
        }
    }

    const fn 行(self) -> 行 {
        use 直下の項目の形Kind::{ファイル, フォルダー};
        let (名前, 形, 外す, 出す) = match self {
            Self::目印 => ("プロジェクト.blitzproject", ファイル, false, false),
            Self::作業フォルダー => (".blitz", フォルダー, true, false),
            Self::Gitのフォルダー => (".git", フォルダー, false, false),
            Self::ロック => (".blitz-editor-autosave.lock", ファイル, true, false),
            Self::連絡先 => (".blitz-editor-running.json", ファイル, true, false),
            Self::素材のフォルダー => ("素材", フォルダー, false, true),
            Self::Gitattributesのファイル => (".gitattributes", ファイル, false, false),
            Self::Gitignoreのファイル => (".gitignore", ファイル, false, false),
            Self::人物のフォルダー => ("人物", フォルダー, false, true),
            Self::声のフォルダー => ("声", フォルダー, false, true),
            Self::進行のフォルダー => ("進行", フォルダー, false, true),
        };
        行 { 名前, 形, gitから外すか: 外す, エクスプローラーに出すか: 出す }
    }
}
