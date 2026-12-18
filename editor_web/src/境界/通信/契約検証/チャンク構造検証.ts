import type {
    チャンク構造,
    散布の個体,
    散布の設定,
} from '../../../生成/編集資源契約.ts'
import { 配列か, 長整数か, 数値か, オブジェクトか, 文字列か } from './オブジェクト判定.ts'
import { 見下ろし図の下書きの形か } from './見下ろし図の下書き検証.ts'

// 受信したチャンク構造のJSONが型契約に適合しているかを実行時に検査する。
export function チャンク構造の形か(値: unknown): 値 is チャンク構造 {
    if (!オブジェクトか(値) || Object.keys(値).length !== 3) return false
    if (!散布の設定の形か(値['散布'])) return false
    if (!散布の個体一覧の形か(値['散布の個体一覧'])) return false
    return 見下ろし図の下書きの形か(値['見下ろし図の下書き'])
}

export function 散布の設定の形か(値: unknown): 値 is 散布の設定 {
    if (!オブジェクトか(値)) return false
    return 数値か(値['最小間隔メートル']) && 長整数か(値['乱数の種'])
}

export function 散布の個体一覧の形か(値: unknown): 値 is Array<散布の個体> {
    if (!配列か(値)) return false
    return 値.every(散布の個体の形か)
}

export function 散布の個体の形か(値: unknown): 値 is 散布の個体 {
    if (!オブジェクトか(値)) return false
    return (
        文字列か(値['安定識別子']) &&
        数値か(値['チャンク中心からの東メートル']) &&
        数値か(値['チャンク中心からの南メートル'])
    )
}
