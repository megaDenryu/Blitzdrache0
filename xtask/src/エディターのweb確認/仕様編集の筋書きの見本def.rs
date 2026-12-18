//! @explain 仕様編集の筋書きが使う、移植元の形の仕様データ2つ。プロジェクトフォルダーへ置く元のデータと、それを置き換える新しいデータである。
//! 元のデータは、シート2枚と、値オブジェクト(列挙)・複数のバリアント・列・行を持つ。新しいデータは、元のデータの最初のシートの共用体名を変え、行を1つ足したものである。
//! JSON は読み書きに専用の道具を使わず、文字列のままプロジェクトフォルダーへ書き、コマンドの本文へ載せる。

/// @coupled プロジェクトフォルダーへ置く元の仕様データ(移植元の `仕様データ.json` と同じ形)。
pub(super) const プロジェクトフォルダーへ置く仕様データ: &str = concat!(
    r#"[{"id":"sheet_1","name":"キャラクター仕様","unionName":"Character","description":"","#,
    r#""valueObjects":[{"name":"Element","baseType":"enum","options":["火","水"]}],"#,
    r#""variants":[{"tag":"Player","columns":[{"key":"id","type":"autoid","prefix":"No."},{"key":"name","type":"string"},{"key":"element","type":"Element","options":["火","水"]}],"#,
    r#""rows":[{"id":"No.1","name":"炎の戦士","element":"火"}]},{"tag":"Empty","columns":[],"rows":[]}]},"#,
    r#"{"id":"sheet_2","name":"道具仕様","unionName":"Item","description":"","valueObjects":[],"variants":[]}]"#,
);

/// @explain 置き換える新しい仕様データ。最初のシートの共用体名が `Hero` になり、行が1つ増える。
pub(super) const 置き換える仕様データ: &str = concat!(
    r#"[{"id":"sheet_1","name":"キャラクター仕様","unionName":"Hero","description":"","#,
    r#""valueObjects":[{"name":"Element","baseType":"enum","options":["火","水"]}],"#,
    r#""variants":[{"tag":"Player","columns":[{"key":"id","type":"autoid","prefix":"No."},{"key":"name","type":"string"},{"key":"element","type":"Element","options":["火","水"]}],"#,
    r#""rows":[{"id":"No.1","name":"炎の戦士","element":"火"},{"id":"No.2","name":"水の魔法使い","element":"水"}]},{"tag":"Empty","columns":[],"rows":[]}]},"#,
    r#"{"id":"sheet_2","name":"道具仕様","unionName":"Item","description":"","valueObjects":[],"variants":[]}]"#,
);
