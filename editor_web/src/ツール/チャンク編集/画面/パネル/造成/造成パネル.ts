import { div, span, DivC, ButtonC, LV2HtmlComponentBase, 配線ポート } from 'sengen-ui'
import type { I配線可能 } from 'sengen-ui'
import type { 造成筆致Kind } from '../../../../../生成/編集資源契約.ts'
import { スライダー項目 } from '../共通/スライダー項目.ts'
import { パネル, 見出し行, 補助テキスト, ボタングループ, ブラシ種別ボタン } from './スタイル.css.ts'

export interface I造成パネル配線 {
    readonly on筆致種別変更: (種別: 造成筆致Kind) => void
    readonly on半径変更: (半径: number) => void
    readonly on強さ変更: (強さ: number) => void
}

const 筆致種別一覧: readonly { readonly 種別: 造成筆致Kind; readonly ラベル: string }[] = [
    { 種別: '盛る', ラベル: '盛土/削り' },
    { 種別: '平す', ラベル: '平滑化' },
    { 種別: '水平にする', ラベル: '水平化' },
]

class 筆致選択ボタン extends ButtonC {
    public constructor(ラベル: string, 選択中: boolean) {
        super({ class: ブラシ種別ボタン, text: ラベル })
        this.setAttribute('data-selected', 選択中 ? 'true' : 'false')
        this.setTooltip(ラベル)
    }

    public set選択状態(選択中: boolean): this {
        this.setAttribute('data-selected', 選択中 ? 'true' : 'false')
        return this
    }
}

// これから地形へ当てる筆の種類・半径・強さを選ぶLV2素部品。インスペクターへ置く。
export class 造成パネル extends LV2HtmlComponentBase implements I配線可能<I造成パネル配線> {
    protected _componentRoot: DivC
    private readonly _配線: 配線ポート<I造成パネル配線> = new 配線ポート<I造成パネル配線>('造成パネル')
    private readonly _ボタンマップ: Map<造成筆致Kind, 筆致選択ボタン> = new Map<造成筆致Kind, 筆致選択ボタン>()
    private readonly _半径スライダー: スライダー項目
    private readonly _強さスライダー: スライダー項目

    public constructor(初期種別: 造成筆致Kind, 初期半径: number, 初期強さ: number) {
        super()
        this._半径スライダー = new スライダー項目('筆の半径', 5, 60, 1, 初期半径, 'm')
        this._強さスライダー = new スライダー項目('筆の強さ', 0.05, 2.0, 0.05, 初期強さ)
        this._componentRoot = this._ルートを構築する(初期種別)
    }

    public 配線する(配線: I造成パネル配線): this {
        this._配線.配線する(配線)
        this._半径スライダー.配線する({ on値変更: (v) => this._配線.先.on半径変更(v) })
        this._強さスライダー.配線する({ on値変更: (v) => this._配線.先.on強さ変更(v) })
        return this
    }

    public 筆致種別を更新する(選択種別: 造成筆致Kind): void {
        for (const [種別, ボタン] of this._ボタンマップ.entries()) {
            ボタン.set選択状態(種別 === 選択種別)
        }
    }

    public override delete(): void {
        this._半径スライダー.delete()
        this._強さスライダー.delete()
        super.delete()
    }

    private _ルートを構築する(初期種別: 造成筆致Kind): DivC {
        return (
            div({ class: パネル }).childs([
                div({ class: 見出し行 }).childs([
                    span({ text: '地形のブラシ' }).setTooltip('地形のブラシ'),
                    span({ class: 補助テキスト, text: '[シフト: 削り / 平滑化]' }).setTooltip('[シフト: 削り / 平滑化]')]),
                div({ class: ボタングループ }).childs(
                    筆致種別一覧.map(({ 種別, ラベル }) => {
                        const btn = new 筆致選択ボタン(ラベル, 種別 === 初期種別)
                        this._ボタンマップ.set(種別, btn)
                        return btn.onClick(() => {
                            this.筆致種別を更新する(種別)
                            this._配線.先.on筆致種別変更(種別)
                        })
                    }),
                ),
                this._半径スライダー,
                this._強さスライダー])
        )
    }
}
