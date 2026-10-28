// このファイルは ts-rs で Rust の型から生成したものである。手で書き換えない。
// 生成し直す手順(リポジトリの根で実行する):
//   cargo xtask contract-export

export const 仕様編集の道具の種類の名前 = "仕様編集" as const;
export type 仕様編集の道具の表示用の素データ = 仕様データの素データ;
export type 仕様編集の道具のコマンドの素データ = 仕様データの素データ;
export type 仕様データの素データ = Array<仕様シート素データ>;
export type 値オブジェクト基底型 = "string" | "number" | "boolean" | "enum";
export type 値オブジェクト素データ = { name: string, baseType: 値オブジェクト基底型, options?: Array<string> | null, };
export type 仕様カラム素データ = { key: string, type: string, prefix?: string | null, options?: Array<string> | null, };
export type 仕様バリアント素データ = { tag: string, columns: Array<仕様カラム素データ>, rows: Array<{ [key in string]: string }>, };
export type 仕様シート素データ = { id: string, name: string, unionName: string, description: string, valueObjects: Array<値オブジェクト素データ>, variants: Array<仕様バリアント素データ>, };
