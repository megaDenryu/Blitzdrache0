import { 大域造成パネル } from '../造成/大域造成パネル.ts'
import { 大域造成の筆の初期値 } from '../../下パネル/大域の筆の初期値.ts'
import { スライス仕様パネル } from '../スライス/index.ts'
import { 大域永続化パネル } from '../永続化/index.ts'

// 造成の筆、切り出し、保存の部品を一つのインスペクター用にまとめる。
export class 大域インスペクター部品 {
    private constructor(
        public readonly 大域の筆: 大域造成パネル,
        public readonly スライス: スライス仕様パネル,
        public readonly 永続化: 大域永続化パネル,
    ) {}

    public static create(): 大域インスペクター部品 {
        return new 大域インスペクター部品(
            new 大域造成パネル(大域造成の筆の初期値.種別, 大域造成の筆の初期値.半径メートル, 大域造成の筆の初期値.強さ),
            new スライス仕様パネル(),
            new 大域永続化パネル(),
        )
    }

    public delete(): void {
        this.大域の筆.delete()
        this.スライス.delete()
        this.永続化.delete()
    }
}
