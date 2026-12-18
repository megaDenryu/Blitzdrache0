//! @explain @purpose @contract @coupled @see 選んでいる配置情報のTransformのマクロ: `配置情報の種類の一覧!` が呼び、`選んでいる配置情報のTransform` と、選んでいる配置情報からそれを読む振り分けと、それからTransformを置き換えるコマンドを作る振り分けを生成するマクロ。
//! `選んでいる配置情報のTransform` は、選択肢ごとに識別子とその種類の `配置情報のTransform` を組にして持つ。識別子とTransformを1つの選択肢に入れるのは、ある種類の物へ別の種類のTransformを渡す組を型が作らせないためである。
//! ギズモはドラッグの間、この値の位置と、種類ごとの型のままの回転と大きさを変え、放したときにこの値からコマンドを作る。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の5。
//! 注意: `macro_rules!` の本体と規則の展開を波括弧でなく角括弧で囲む。`cargo xtask conform` の設計解釈マーカーの検査は波括弧の入れ子で項目の位置を数え、波括弧の `macro_rules!` の中に書いた型の定義とそのマーカーの実装を局所の位置の同名の定義として一意に決められないためである。角括弧で囲むと、生成する型の定義とマーカーの実装がこのファイルの直下の項目として読まれ、マーカーの法則がこの定義の本文へ当たる。

/// @explain @contract `選んでいる配置情報のTransform` とその振り分けを生成する。`配置情報の種類の一覧!` だけが呼ぶ。
#[doc(hidden)]
#[macro_export]
macro_rules! 選んでいる配置情報のTransformを作る [
    ($($種類:ident => $格納先:ident),+) => [
        /// @proof 選んでいる配置情報のTransformとは、選んでいる配置情報の識別子と、その種類の型のままの `配置情報のTransform` の組のことである。`配置情報の種類の一覧!` が生成する。
        #[derive(Debug, Clone, PartialEq)]
        pub enum 選んでいる配置情報のTransform {
            $(
                #[doc = concat!("種類「", stringify!($種類), "」の配置情報の識別子とTransform。")]
                $種類(
                    <$crate::$格納先<'static> as $crate::配置情報格納先<'static>>::識別子,
                    $crate::配置情報のTransform<<$crate::$格納先<'static> as $crate::配置情報格納先<'static>>::回転, <$crate::$格納先<'static> as $crate::配置情報格納先<'static>>::大きさ>,
                ),
            )+
        }

        impl blitz_design::M不変Data for 選んでいる配置情報のTransform {}
        impl blitz_design::MValueObject for 選んでいる配置情報のTransform {}

        impl 選んでいる配置情報のTransform {
            pub fn 対象(&self) -> 選んでいる配置情報 {
                match self {
                    $(Self::$種類(識別子, _) => 選んでいる配置情報::$種類(識別子.clone()),)+
                }
            }

            pub fn 位置(&self) -> ::blitz_math::大域ワールド位置 {
                match self {
                    $(Self::$種類(_, transform) => transform.位置(),)+
                }
            }

            /// @explain 位置を置き換えた値。回転と大きさは種類ごとの型のまま残す。
            #[must_use]
            pub fn with位置(self, 位置: ::blitz_math::大域ワールド位置) -> Self {
                match self {
                    $(Self::$種類(識別子, transform) => Self::$種類(識別子, transform.with位置(位置)),)+
                }
            }

            /// @explain この値のTransformで、対象の配置情報のTransformを置き換えるコマンド。対象が世界のファイルに無ければ `選んでいる配置情報が無い` を返す。
            pub fn try_transformを置き換えるコマンドを作る(&self, ファイル: &$crate::世界のファイル) -> Result<$crate::世界のファイルCommand, $crate::配置情報のコマンドの生成Error> {
                use $crate::配置情報格納先 as _;
                use $crate::配置情報格納先の共通手順 as _;
                match self {
                    $(Self::$種類(識別子, transform) => {
                        let 格納先 = <$crate::$格納先 as $crate::配置情報格納先>::from世界のファイル(ファイル);
                        格納先.try_find配置情報(識別子)?;
                        Ok(格納先.try_transformを置き換えるコマンドを作る(識別子, *transform)?)
                    })+
                }
            }
        }

        impl 選んでいる配置情報 {
            /// @explain 選んでいる配置情報の、今の世界のファイルでのTransform。世界のファイルに無ければ無い。
            pub fn find_transform(&self, ファイル: &$crate::世界のファイル) -> Option<選んでいる配置情報のTransform> {
                use $crate::配置情報::配置情報 as _;
                use $crate::配置情報格納先 as _;
                match self {
                    $(Self::$種類(識別子) => <$crate::$格納先 as $crate::配置情報格納先>::from世界のファイル(ファイル)
                        .find配置情報(識別子)
                        .map(|配置情報| 選んでいる配置情報のTransform::$種類(識別子.clone(), 配置情報.transform())),)+
                }
            }
        }
    ];
];
