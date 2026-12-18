//! @explain @contract @see @rejected @external 配置情報の一覧の行のマクロ: `配置情報の種類の一覧!` が呼び、一覧のパネルの1行の `配置情報の一覧の行` と、世界のファイルから行listを作る `配置情報の一覧の行List` を生成するマクロ。
//! 行の順は、種類の一覧の順に種類をまとめ、種類の中は画面に出す名前の順、同じ名前は識別子の順である。層6がファイルと選択が変わったときに作り、描画のたびには作らない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「一覧のパネル」の2と5。
//! 注意: `macro_rules!` の本体と規則の展開を波括弧でなく角括弧で囲む。`cargo xtask conform` の設計解釈マーカーの検査は波括弧の入れ子で項目の位置を数え、波括弧の `macro_rules!` の中に書いた型の定義とそのマーカーの実装を局所の位置の同名の定義として一意に決められないためである。角括弧で囲むと、生成する型の定義とマーカーの実装がこのファイルの直下の項目として読まれ、マーカーの法則がこの定義の本文へ当たる。

/// @explain @contract `配置情報の一覧の行` と `配置情報の一覧の行List` を生成する。`配置情報の種類の一覧!` だけが呼ぶ。
#[doc(hidden)]
#[macro_export]
macro_rules! 配置情報の一覧の行を作る [
    ($($種類:ident => $格納先:ident),+) => [
        /// @proof 配置情報の一覧の行とは、一覧のパネルの1行が指す配置情報と、その種類の表示名と、画面に出す名前の組のことである。`配置情報の種類の一覧!` が生成する。
        #[derive(Debug, Clone, PartialEq)]
        pub struct 配置情報の一覧の行 {
            対象: 選んでいる配置情報,
            種類の表示名: $crate::配置情報の種類の表示名,
            名前: $crate::画面に出す名前,
        }

        impl blitz_design::M不変Data for 配置情報の一覧の行 {}
        impl blitz_design::MValueObject for 配置情報の一覧の行 {}

        impl 配置情報の一覧の行 {
            /// @explain 行を押したときに選ぶ配置情報。
            pub fn 対象(&self) -> &選んでいる配置情報 {
                &self.対象
            }

            pub fn 種類の表示名(&self) -> $crate::配置情報の種類の表示名 {
                self.種類の表示名
            }

            pub fn 画面に出す名前(&self) -> &$crate::画面に出す名前 {
                &self.名前
            }
        }

        /// @proof @contract 配置情報の一覧の行Listとは、世界のファイルの配置情報を、種類ごとにまとめて名前の順に並べた一覧の行の集まりのことである。`配置情報の種類の一覧!` が生成する。
        #[derive(Debug, Clone, PartialEq, Default)]
        pub struct 配置情報の一覧の行List(Vec<配置情報の一覧の行>);

        impl blitz_design::M不変Data for 配置情報の一覧の行List {}
        impl blitz_design::MValueObject for 配置情報の一覧の行List {}

        impl 配置情報の一覧の行List {
            pub fn from世界のファイル(ファイル: &$crate::世界のファイル) -> Self {
                use $crate::配置情報::配置情報 as _;
                use $crate::配置情報格納先の共通手順 as _;
                let mut 行list = Vec::new();
                $(
                    let 種類の表示名 = <$crate::$格納先 as $crate::配置情報格納先>::種類の表示名;
                    行list.extend(<$crate::$格納先 as $crate::配置情報格納先>::from世界のファイル(ファイル).名前の順の配置情報list().into_iter().map(|配置情報| 配置情報の一覧の行 {
                        対象: 選んでいる配置情報::$種類(blitz_design::MEntity::識別子(&配置情報).clone()),
                        種類の表示名,
                        名前: 配置情報.画面に出す名前().clone(),
                    }));
                )+
                Self(行list)
            }

            pub fn 行list(&self) -> &[配置情報の一覧の行] {
                &self.0
            }
        }

        const _: () = {
            use blitz_design::M射影関数;
            use $crate::世界のファイル;
            const _: M射影関数<世界のファイル, 配置情報の一覧の行List> = M射影関数::new(配置情報の一覧の行List::from世界のファイル);
        };
    ];
];
