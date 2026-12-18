import { div, DivC, LV2部品集約Base } from 'sengen-ui'
import { 大域インスペクター部品 } from './大域インスペクター部品.ts'
import { インスペクター枠 } from './スタイル.css.ts'

// 右サイドバーへ大域の造成・チャンクの切り出し・保存の設定を並べる。
export class 大域インスペクターパネル extends LV2部品集約Base<大域インスペクター部品> {
    protected _componentRoot: DivC
    public readonly 部品: 大域インスペクター部品

    public constructor() {
        super()
        this.部品 = 大域インスペクター部品.create()
        this._componentRoot = this._ルートを構築する(this.部品)
    }

    protected _ルートを構築する(部品: 大域インスペクター部品): DivC {
        return (
            div({ class: インスペクター枠 }).childs([
                部品.大域の筆,
                部品.スライス,
                部品.永続化])
        )
    }

    public override delete(): void {
        this.部品.delete()
        super.delete()
    }
}
