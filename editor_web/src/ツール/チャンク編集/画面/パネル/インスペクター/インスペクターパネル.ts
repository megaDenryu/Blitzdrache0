import { div, DivC, LV2部品集約Base } from 'sengen-ui'
import type { 編集モード } from '../モード切替/モード定義.ts'
import { インスペクター部品 } from './インスペクター部品.ts'
import { インスペクター枠 } from './スタイル.css.ts'

// 右サイドバーにブラシ・地表材質・散布・見下ろし図・保存の設定を並べる。
export class インスペクターパネル extends LV2部品集約Base<インスペクター部品> {
    protected _componentRoot: DivC
    public readonly 部品: インスペクター部品

    public constructor() {
        super()
        this.部品 = インスペクター部品.create()
        this._componentRoot = this._ルートを構築する(this.部品)
    }

    public モードに応じて表示する(モード: 編集モード): void {
        this.部品.等高線.setStyleCSS({ display: モード === '等高線' ? '' : 'none' })
        this.部品.粗マス.setStyleCSS({ display: モード === '粗マス' ? '' : 'none' })
    }

    protected _ルートを構築する(部品: インスペクター部品): DivC {
        return (
            div({ class: インスペクター枠 }).childs([
                部品.等高線,
                部品.粗マス,
                部品.地形のブラシ,
                部品.地表の材質,
                部品.散布,
                部品.地表の焼き直し,
                部品.永続化])
        )
    }

    public override delete(): void {
        this.部品.delete()
        super.delete()
    }
}
