import type { 楽曲編集コマンド } from '../../../生成/編集資源契約.ts'
import type { 楽曲編集状態 } from '../編集モデル/index.ts'
import type { 差し戻し断片 } from './差し戻し断片.ts'
import { apply打点を消すコマンド, apply打点を置くコマンド } from './単一打点コマンド適用.ts'
import {
    applyパターンの打点を全部消すコマンド,
    apply範囲の打点を消すコマンド,
    apply音を伸ばすコマンド,
} from './範囲打点コマンド適用.ts'
import {
    applyトラックの楽器を変えるコマンド,
    applyトラックの進行の割り当てを変えるコマンド,
    applyトラックの音量を変えるコマンド,
    applyミキサー設定を変えるコマンド,
    applyテンポを変えるコマンド,
    apply楽曲の表示名を変えるコマンド,
} from './楽曲属性コマンド適用.ts'
import {
    applyパターンを追加するコマンド,
    applyパターンを削除するコマンド,
} from './パターン追加削除コマンド適用.ts'
import {
    applyパターンの進行を変えるコマンド,
    applyパターンの表示名を変えるコマンド,
} from './パターン変更コマンド適用.ts'
import { applyパターンの小節数を変えるコマンド } from './パターン小節数コマンド適用.ts'
import {
    apply独自の進行を削除するコマンド,
    apply独自の進行を保存するコマンド,
} from './独自進行コマンド適用.ts'
import {
    apply曲の節を削除するコマンド,
    apply曲の節を変えるコマンド,
    apply曲の節を並べ替えるコマンド,
} from './曲構成コマンド適用.ts'
import {
    apply曲の節を挿入するコマンド,
    apply曲の節を追加するコマンド,
} from './曲構成追加挿入コマンド適用.ts'

// 楽曲編集コマンドを編集状態へ適用し、差し戻し断片を返す。
export function apply楽曲編集コマンド(
    状態: 楽曲編集状態,
    コマンド: 楽曲編集コマンド,
): 差し戻し断片 {
    switch (コマンド.種類) {
        case '打点を置く':
            return apply打点を置くコマンド(状態, コマンド.値)
        case '打点を消す':
            return apply打点を消すコマンド(状態, コマンド.値)
        case '音を伸ばす':
            return apply音を伸ばすコマンド(状態, コマンド.値)
        case '範囲の打点を消す':
            return apply範囲の打点を消すコマンド(状態, コマンド.値)
        case 'パターンの打点を全部消す':
            return applyパターンの打点を全部消すコマンド(状態, コマンド.値)
        case 'テンポを変える':
            return applyテンポを変えるコマンド(状態, コマンド.値)
        case 'ミキサー設定を変える':
            return applyミキサー設定を変えるコマンド(状態, コマンド.値)
        case '楽曲の表示名を変える':
            return apply楽曲の表示名を変えるコマンド(状態, コマンド.値)
        case 'トラックの楽器を変える':
            return applyトラックの楽器を変えるコマンド(状態, コマンド.値)
        case 'トラックの音量を変える':
            return applyトラックの音量を変えるコマンド(状態, コマンド.値)
        case 'トラックの進行の割り当てを変える':
            return applyトラックの進行の割り当てを変えるコマンド(状態, コマンド.値)
        case 'パターンを追加する':
            return applyパターンを追加するコマンド(状態, コマンド.値)
        case 'パターンを削除する':
            return applyパターンを削除するコマンド(状態, コマンド.値)
        case 'パターンの進行を変える':
            return applyパターンの進行を変えるコマンド(状態, コマンド.値)
        case 'パターンの表示名を変える':
            return applyパターンの表示名を変えるコマンド(状態, コマンド.値)
        case 'パターンの小節数を変える':
            return applyパターンの小節数を変えるコマンド(状態, コマンド.値)
        case '独自の進行を保存する':
            return apply独自の進行を保存するコマンド(状態, コマンド.値)
        case '独自の進行を削除する':
            return apply独自の進行を削除するコマンド(状態, コマンド.値)
        case '曲の節を追加する':
            return apply曲の節を追加するコマンド(状態, コマンド.値)
        case '曲の節を挿入する':
            return apply曲の節を挿入するコマンド(状態, コマンド.値)
        case '曲の節を変える':
            return apply曲の節を変えるコマンド(状態, コマンド.値)
        case '曲の節を削除する':
            return apply曲の節を削除するコマンド(状態, コマンド.値)
        case '曲の節を並べ替える':
            return apply曲の節を並べ替えるコマンド(状態, コマンド.値)
    }
    const 網羅性検査: never = コマンド
    throw new Error(`未対応の楽曲編集コマンド種類: ${JSON.stringify(網羅性検査)}`)
}
