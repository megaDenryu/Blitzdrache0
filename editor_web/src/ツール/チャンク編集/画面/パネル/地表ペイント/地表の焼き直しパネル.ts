import { div, span, button, DivC, LV2HtmlComponentBase, 配線ポート } from 'sengen-ui'
import type { I配線可能 } from 'sengen-ui'
import { パネル, 見出し, ベイク区画, アクションボタン } from './スタイル.css.ts'

export interface I地表の焼き直しパネル配線 {
    readonly on急勾配ベイク: () => void
}

// チャンク全体の地表材質を機械の規則で焼き直す操作をまとめたLV2素部品。右サイドバーへ置く。
// 塗る材質を選ぶ筆と分けてあるのは、こちらが「これから使う道具」ではなく、
// いま開いているチャンクへ効く設定と操作だからである(設計正本の判断14)。
export class 地表の焼き直しパネル extends LV2HtmlComponentBase implements I配線可能<I地表の焼き直しパネル配線> {
    protected _componentRoot: DivC
    private readonly _配線: 配線ポート<I地表の焼き直しパネル配線> = new 配線ポート<I地表の焼き直しパネル配線>('地表の焼き直しパネル')

    public constructor() {
        super()
        this._componentRoot = this._ルートを構築する()
    }

    public 配線する(配線: I地表の焼き直しパネル配線): this {
        this._配線.配線する(配線)
        return this
    }

    private _ルートを構築する(): DivC {
        return (
            div({ class: パネル }).childs([
                span({ class: 見出し, text: '地表の焼き直し' }).setTooltip('地表の焼き直し'),
                div({ class: ベイク区画 }).childs([
                    button({ class: アクションボタン, text: '急勾配(>30度)を自動で岩肌にベイク' })
                        .setTooltip('急勾配(>30度)を自動で岩肌にベイク')
                        .onClick(() => this._配線.先.on急勾配ベイク())])])
        )
    }
}
