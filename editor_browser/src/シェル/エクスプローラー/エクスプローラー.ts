import { div, LV2部品集約Base, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { 置き場からの相対パスの表記, 道具の種類の名前 } from '../../生成/Webの契約.ts'
import type { 保存先の一覧の状態 } from '../モデル/保存先の一覧の状態.ts'
import type { 道具のページの登録簿 } from '../登録簿/道具のページの登録簿.ts'
import { 保存先の一覧の領域 } from './保存先の一覧の領域.ts'
import { 新しく作るフォーム } from './新しく作るフォーム.ts'
import { エクスプローラーのクラス } from './style.css.ts'

export interface Iエクスプローラー配線 {
    on開く(道具: 道具の種類の名前, 保存先: 置き場からの相対パスの表記): void
    on新しく作る(道具: 道具の種類の名前, 保存先: 置き場からの相対パスの表記): void
}

class エクスプローラー部品 {
    private constructor(
        readonly フォーム: 新しく作るフォーム,
        readonly 一覧: 保存先の一覧の領域,
    ) {}

    static 作る(): エクスプローラー部品 {
        return new エクスプローラー部品(new 新しく作るフォーム(), new 保存先の一覧の領域())
    }
}

// エクスプローラーとは、保存先を道具ごとに並べて、押すと開き、道具を選んで名前を打つと新しく作る画面の部品のことである。
// 広い画面では左の列、狭い画面では引き出しの中に置く。
export class エクスプローラー extends LV2部品集約Base<エクスプローラー部品> implements I配線可能<Iエクスプローラー配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<Iエクスプローラー配線>('エクスプローラー')
    private readonly _部品: エクスプローラー部品
    private 前の一覧: 保存先の一覧の状態 | null = null

    constructor() {
        super()
        this._部品 = エクスプローラー部品.作る()
        this._componentRoot = this._ルートを構築する(this._部品)
    }

    protected _ルートを構築する(部品: エクスプローラー部品): DivC {
        return (
            div({ class: エクスプローラーのクラス }).childs([
                部品.フォーム.配線する({ on作る: (道具, 保存先) => this._配線.先.on新しく作る(道具, 保存先) }),
                部品.一覧.配線する({ on開く: (道具, 保存先) => this._配線.先.on開く(道具, 保存先) })])
        )
    }

    配線する(配線: Iエクスプローラー配線): this {
        this._配線.配線する(配線)
        return this
    }

    // 一覧が前と同じ値なら、何も作り直さない。押している途中の項目と選択欄を、無関係な通知で壊さないためである。
    映す(一覧: 保存先の一覧の状態, 登録簿: 道具のページの登録簿): void {
        if (一覧 === this.前の一覧) return
        this.前の一覧 = 一覧
        this._部品.一覧.映す(一覧, 登録簿)
        const 候補List = 一覧.種類 === '一覧' ? 一覧.道具ごと.filter((道具) => 登録簿.登録されているか(道具.道具の種類)) : []
        this._部品.フォーム.道具を映す(候補List.map((道具) => ({ 道具の種類: 道具.道具の種類, 拡張子: 道具.拡張子 })))
    }
}
