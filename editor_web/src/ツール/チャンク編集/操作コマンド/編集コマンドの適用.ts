import type { 編集コマンド } from '../../../生成/編集資源契約.ts'
import type { ワールド編集状態 } from '../編集モデル/index.ts'
import type { 差し戻し断片 } from './差し戻し断片.ts'
import { apply造成筆致, apply材質の筆致 } from './筆致コマンド適用.ts'
import {
    apply散布設定を変更するコマンド,
    apply急勾配を岩肌へベイクするコマンド,
} from './ベイクコマンド適用.ts'
import { apply見下ろし図コマンド } from './見下ろし図コマンド適用.ts'

// 編集コマンドを編集モデルへ適用し、差し戻し断片を返す。
export function apply編集コマンド(
    状態: ワールド編集状態,
    コマンド: 編集コマンド,
): 差し戻し断片 {
    switch (コマンド.種類) {
        case '造成筆致':
            return apply造成筆致(状態, コマンド.値)
        case '材質の筆致':
            return apply材質の筆致(状態, コマンド.値)
        case '散布設定を変更する':
            return apply散布設定を変更するコマンド(状態, コマンド.値)
        case '急勾配を岩肌へベイクする':
            return apply急勾配を岩肌へベイクするコマンド(状態, コマンド.値)
        case '等高線を追加する':
        case '等高線を変更する':
        case '等高線を削除する':
        case '粗マスを塗る':
        case '等高線から高さ場を生成する':
        case '粗マスから地形を生成する':
        case '高さ場から等高線を導く':
        case '高さ場から粗マスを導く':
            return apply見下ろし図コマンド(状態, コマンド)
    }
    const 網羅性検査: never = コマンド
    throw new Error(`未対応の編集コマンド種類: ${JSON.stringify(網羅性検査)}`)
}
