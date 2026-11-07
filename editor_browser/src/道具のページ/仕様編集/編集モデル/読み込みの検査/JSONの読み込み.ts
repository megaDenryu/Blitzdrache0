import { ファイルを置き換えるコマンド } from '../コマンド/ファイルを置き換えるコマンド.ts'
import { 素データからファイルを作る } from '../素データ変換.ts'
import type { 仕様シート素データ } from '../../../../生成/仕様編集.ts'
import { 仕様データ一覧の形か } from './仕様データ検証.ts'

export type JSON読み込みの結果 =
    | { readonly 区分: '読み込める'; readonly コマンド: ファイルを置き換えるコマンド }
    | { readonly 区分: '空'; readonly 理由: string }
    | { readonly 区分: '形が合わない'; readonly 理由: string }

// 選んだファイルの解析済みJSONが仕様データの形かを確かめ、合えばファイルを置き換えるコマンドを返す。
// 合わない要素を空のシートで置き換えると、書き戻しでもとのデータが消えるため、合わないときは何も作らない。
// 同じ識別子のシートが2枚以上あるときも読み込まない。シートを指す操作は識別子で指すため、2枚ともに当たってしまうためである。
export function JSONを読み込む(解析済みJSON: unknown): JSON読み込みの結果 {
    if (!仕様データ一覧の形か(解析済みJSON)) {
        return { 区分: '形が合わない', 理由: '取り込んだJSONが仕様データの型契約と一致しなかった' }
    }
    if (解析済みJSON.length === 0) {
        return { 区分: '空', 理由: '取り込んだJSONにシートが1枚も無かった' }
    }
    const 重なった識別子 = 重なったシート識別子を探す(解析済みJSON)
    if (重なった識別子 !== undefined) {
        return { 区分: '形が合わない', 理由: `同じ識別子「${重なった識別子}」のシートが2枚以上あった` }
    }
    return { 区分: '読み込める', コマンド: new ファイルを置き換えるコマンド(素データからファイルを作る(解析済みJSON)) }
}

// 2枚目以降に現れた、すでに出た識別子を返す。重なりが無ければ undefined を返す。
function 重なったシート識別子を探す(シートList: readonly 仕様シート素データ[]): string | undefined {
    const 出た識別子 = new Set<string>()
    for (const シート of シートList) {
        if (出た識別子.has(シート.id)) return シート.id
        出た識別子.add(シート.id)
    }
    return undefined
}
