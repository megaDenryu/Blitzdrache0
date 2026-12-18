//! @purpose @see 設計解釈マーカーの正本の一覧。`blitz_design` の `設計解釈マーカー.rs` が宣言するマーカーを列挙し、2つの基底の契約(`M不変Data` と `M共有される不変Data`)と4つの軸ごとの一覧を持つ。
//! 排他の組と、上位の分類を分ける下位の分類の組は、その法則を検査する `分類の排他と網羅の検査.rs` が持つ(組ごとの理由の文言と同じ場所に置くため)。
//! 構文検査と設計関係の抽出が、マーカーの名前をこの一覧からだけ得る。
//! 関数の役割(`M射影関数`・`M解釈関数`・`M状態遷移関数` など。全部は `_doc/設計/設計オントロジー.md` 第3節が並べる)は境界付きの newtype であってトレイトのマーカーではないため、この一覧に現れない。

/// @explain 設計解釈マーカーの一覧。`blitz_design` の `設計解釈マーカー.rs` が宣言するマーカーのうち、検査が照合するものを並べる。選択肢の名前はマーカーの名前をそのまま写す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 設計解釈マーカー {
    M不変Data,
    M共有される不変Data,
    MStateMachineCommandInput,
    MCommand,
    MCommandTuple,
    MModelEvent,
    MStateMachineReadOnlyInput,
    MModelState,
    MUninterpretedInput,
    MRawInput,
    MNormalizedInput,
    M観測結果,
    MValueObject,
    MEntity,
    MEntityIdentifier,
    M不変Entity,
    M可変Entity,
    MParameter,
    MOptions,
    MResult,
}

impl 設計解釈マーカー {
    /// @explain データの役割の軸(`M不変Data` を除く。`M不変Data` はデータの役割の一種でなく、複数のデータの役割が共有する基底の契約である)。正規形・別名・再公開・波括弧付きのモジュールの検査の対象である。
    pub const fn データの役割一覧() -> [Self; 10] {
        [
            Self::MStateMachineCommandInput,
            Self::MCommand,
            Self::MCommandTuple,
            Self::MModelEvent,
            Self::MStateMachineReadOnlyInput,
            Self::MModelState,
            Self::MUninterpretedInput,
            Self::MRawInput,
            Self::MNormalizedInput,
            Self::M観測結果,
        ]
    }

    /// @contract `M不変Data` を上位トレイトに持つデータの役割。これらを実装する型の定義にも純粋データ規約を当てる(`impl M不変Data for` の置き場所は問わない)。
    /// 検査器が型の定義をたどる必要があるのはこの一覧と `M不変Data` と `MParameter` と `MResult`(正本の標準の `Result` への包括の実装を除く)だけである。
    /// データの役割はどれも `M不変Data` を上位トレイトに持つ(下位の分類は上位の分類を通して持つ)ため、この一覧はデータの役割の一覧と同じである。
    pub const fn 純粋データの役割一覧() -> [Self; 10] {
        Self::データの役割一覧()
    }

    /// @contract 存在の分類の軸。純粋データ規約の対象にはしない(`MEntity` は `M不変Data` を要求しないため)。`M不変Data` を上位トレイトに持つものは `impl M不変Data for` の行を通して検査される。
    pub const fn 存在の分類一覧() -> [Self; 3] {
        [Self::MValueObject, Self::MEntity, Self::MEntityIdentifier]
    }

    /// @contract 変更可能性の軸(エンティティの不変と可変)。同じ型が両方を名乗ることは `排他の分類を同時に名乗っていないこと` が違反にする。
    pub const fn 変更可能性一覧() -> [Self; 2] {
        [Self::M不変Entity, Self::M可変Entity]
    }

    /// @contract 関数境界の役割の軸。`MParameter` と `MOptions` は `M不変Data` を上位トレイトに持つため、純粋データ規約は `impl M不変Data for` の行を通して掛かる。
    /// `MParameter` には加えて `Option<` のフィールドを持たないことを課す(`パラメータの表明.rs`)。同じ型が両方を名乗ることは `排他の分類を同時に名乗っていないこと` が違反にする。
    /// `MResult` は上位トレイトを持たず、純粋データ規約を課さない(`純粋データの役割一覧` に入れない)。結果は判別型であるという構文の法則として、実装の対象の型が `enum` であることだけを課す(`すべての結果が列挙型であること`。正本 `blitz_design` が持つ標準の `Result` への包括の実装だけが定義をたどらない特例である)。
    pub const fn 関数境界の役割一覧() -> [Self; 3] {
        [Self::MParameter, Self::MOptions, Self::MResult]
    }

    /// @contract 純粋データ規約(参照(`&'static str` を除く)・生ポインタ・内部可変性を持たず、指し先は共有される不変データを指す `Arc` だけ)を当てる基底の契約。
    /// 値を複製して渡す `M不変Data` と、1つの実体を共有して読む `M共有される不変Data` の2つであり、どちらも中身が変わらない純粋な所有データである。
    pub const fn 基底の契約一覧() -> [Self; 2] {
        [Self::M不変Data, Self::M共有される不変Data]
    }

    /// @explain 実装の正規形と再公開の禁止の対象になる全部のマーカー。2つの基底の契約と4つの軸を連ねる。
    pub fn 全部の一覧() -> Vec<Self> {
        Self::基底の契約一覧()
            .into_iter()
            .chain(Self::データの役割一覧())
            .chain(Self::存在の分類一覧())
            .chain(Self::変更可能性一覧())
            .chain(Self::関数境界の役割一覧())
            .collect()
    }

    pub const fn 名前(self) -> &'static str {
        match self {
            Self::M不変Data => "M不変Data",
            Self::M共有される不変Data => "M共有される不変Data",
            Self::MStateMachineCommandInput => "MStateMachineCommandInput",
            Self::MCommand => "MCommand",
            Self::MCommandTuple => "MCommandTuple",
            Self::MModelEvent => "MModelEvent",
            Self::MStateMachineReadOnlyInput => "MStateMachineReadOnlyInput",
            Self::MModelState => "MModelState",
            Self::MUninterpretedInput => "MUninterpretedInput",
            Self::MRawInput => "MRawInput",
            Self::MNormalizedInput => "MNormalizedInput",
            Self::M観測結果 => "M観測結果",
            Self::MValueObject => "MValueObject",
            Self::MEntity => "MEntity",
            Self::MEntityIdentifier => "MEntityIdentifier",
            Self::M不変Entity => "M不変Entity",
            Self::M可変Entity => "M可変Entity",
            Self::MParameter => "MParameter",
            Self::MOptions => "MOptions",
            Self::MResult => "MResult",
        }
    }
}
