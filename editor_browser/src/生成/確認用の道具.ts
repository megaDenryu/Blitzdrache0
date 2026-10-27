// このファイルは ts-rs で Rust の型から生成したものである。手で書き換えない。
// 生成し直す手順(リポジトリの根で実行する):
//   cargo xtask contract-export

export const 確認用のメモの道具の種類の名前 = "確認用のメモ" as const;
export type 確認用のメモの道具の表示用の素データ = string;
export type 確認用のメモの道具のコマンドの素データ = string;
export const 確認用の数の並びの道具の種類の名前 = "確認用の数の並び" as const;
export type 確認用の数の並びの道具の表示用の素データ = Array<number>;
export type 確認用の数の並びの道具のコマンドの素データ = 確認用の数の並びのコマンドの素データ;
export type 確認用の数の並びのコマンドの素データ = { "種類": "末尾へ足す", 
/**
 * 足す整数。
 */
値: number, } | { "種類": "書き換える", 
/**
 * 0 から数えた位置。
 */
位置: number, 
/**
 * 新しい整数。
 */
値: number, };
