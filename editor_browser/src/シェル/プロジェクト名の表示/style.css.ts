import { style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

export const プロジェクト名の表示のクラス = style({
    flex: '0 0 auto',
    padding: `4px ${見た目.寸法.余白}`,
    backgroundColor: 見た目.色.面,
    borderBottom: `1px solid ${見た目.色.線}`,
    fontSize: 見た目.文字.小さい,
    fontWeight: 'bold',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
    whiteSpace: 'nowrap',
})
