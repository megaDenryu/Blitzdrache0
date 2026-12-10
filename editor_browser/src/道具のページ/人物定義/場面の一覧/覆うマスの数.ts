import type { 進行の表の表示用の素データ } from '../../../生成/人物定義.ts'

// 覆うマスの数とは、場面が合うマスの数のことである。表の素データのマスの、合う場面の番号の中に、その場面の番号が入っているマスを数える。
// 場面の条件を読んで計算し直さない。選ばれるかどうかによらず、合うマスを数える。進行の定義が読めたときだけ数が決まり、そうでなければ undefined を返す。
export function 覆うマスの数(表: 進行の表の表示用の素データ, 場面の番号: number): number | undefined {
    if (表.状態.種類 !== '読めた') return undefined
    return 表.マスlist.filter((マス) => マス.合う場面list.includes(場面の番号)).length
}
