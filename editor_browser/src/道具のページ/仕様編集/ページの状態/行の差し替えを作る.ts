import type { 仕様データの素データ, 仕様編集の道具のコマンドの素データ } from '../../../生成/仕様編集.ts'
import type { 送る操作 } from './送る操作.ts'

type 行の差し替えのコマンド = Extract<仕様編集の道具のコマンドの素データ, { 行の差し替え: unknown }>

// 行の追加・削除では、後続の自動 ID を送らずサーバーで振り直す。
export function 行の差し替えを作る(操作: 送る操作, 前: 仕様データの素データ, 後: 仕様データの素データ): 行の差し替えのコマンド | undefined {
    if (操作.種類 !== '仕様の操作') return undefined
    const 削除 = 操作.消した?.種類 === '行' ? 操作.消した : undefined
    const 位置 = 削除 ?? 操作.行の追加先
    if (位置 === undefined) return undefined
    const シート位置 = 前.findIndex((シート) => シート.id === 位置.シート識別子)
    const { バリアント位置 } = 位置
    const 変更前 = 前[シート位置]?.variants[バリアント位置]
    const 変更後 = 後[シート位置]?.variants[バリアント位置]
    if (変更前 === undefined || 変更後 === undefined) return undefined
    const 開始 = 削除?.行位置 ?? 変更前.rows.length
    const 削除数 = 削除 === undefined ? 0 : 1
    const 挿入 = 削除 === undefined ? 変更後.rows.slice(開始) : []
    return { 行の差し替え: { シート位置, バリアント位置, 開始, 削除数, 挿入 } }
}
