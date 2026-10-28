import { 組み込みのどれかか } from './カラム型.ts'
import type { カラム定義 } from './カラム定義.ts'

// 自動IDカラムの値は、行の並び順から毎回導出する。行の追加・削除・並び替えのたびに
// 呼び直すことで、保存された値と並び順が食い違う状態を作らない。

const 既定のプレフィックス = 'No.'
const 連番の桁数 = 3

export function 自動IDを埋めた行一覧を作る(
    カラム一覧: readonly カラム定義[],
    行一覧: readonly Record<string, string>[],
): readonly Record<string, string>[] {
    const 自動IDカラム一覧 = カラム一覧.filter(カラム => 組み込みのどれかか(カラム.型, 'autoid'))
    if (自動IDカラム一覧.length === 0) return 行一覧

    return 行一覧.map((行, 行番号) => {
        const 新行 = { ...行 }
        for (const カラム of 自動IDカラム一覧) {
            const プレフィックス = カラム.プレフィックス || 既定のプレフィックス
            const 連番 = String(行番号 + 1).padStart(連番の桁数, '0')
            新行[カラム.キー] = `${プレフィックス}${連番}`
        }
        return 新行
    })
}
