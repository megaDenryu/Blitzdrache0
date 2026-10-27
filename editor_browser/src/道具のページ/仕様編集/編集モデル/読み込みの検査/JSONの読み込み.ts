import { 文書を置き換えるコマンド } from '../コマンド/文書を置き換えるコマンド.ts'
import { 素データから文書を作る } from '../素データ変換.ts'
import { 仕様データ一覧の形か } from './仕様データ検証.ts'

export type JSON読み込みの結果 =
    | { readonly 区分: '読み込める'; readonly コマンド: 文書を置き換えるコマンド }
    | { readonly 区分: '空'; readonly 理由: string }
    | { readonly 区分: '形が合わない'; readonly 理由: string }

// 選んだファイルの解析済みJSONが仕様データの形かを確かめ、合えば文書を置き換えるコマンドを返す。
// 合わない要素を空のシートで置き換えると、書き戻しでもとのデータが消えるため、合わないときは何も作らない。
export function JSONを読み込む(解析済みJSON: unknown): JSON読み込みの結果 {
    if (!仕様データ一覧の形か(解析済みJSON)) {
        return { 区分: '形が合わない', 理由: '取り込んだJSONが仕様データの型契約と一致しなかった' }
    }
    if (解析済みJSON.length === 0) {
        return { 区分: '空', 理由: '取り込んだJSONにシートが1枚も無かった' }
    }
    return { 区分: '読み込める', コマンド: new 文書を置き換えるコマンド(素データから文書を作る(解析済みJSON)) }
}
