# Priority Scoring & Eligibility Categories

Used by both UI (`src/utils/scoring.js`) and reports so scores are always identical.

## Formula
`total_points = sum(selected social_cases.points) + members_bonus + income_bonus`

### 1. Social Cases Bonus
Sum of `points` from all linked `social_cases` rows (user-configurable in `SocialCasesView`).

### 2. Family Size Bonus (`members_count`)
- `>= 7` members → **+15**
- `5 - 6` members → **+8**
- `3 - 4` members → **+4**
- `1 - 2` members → **+0**

### 3. Monthly Income Bonus (`monthly_income`, DZD)
- `0` (no income) → **+15**
- `< 15,000` → **+10**
- `< 25,000` → **+5**
- `>= 25,000` → **+0**

## Eligibility / Priority Categories (Tiers)
| Category (Arabic) | Code | Score Range | Badge Style |
| :--- | :--- | :--- | :--- |
| أولوية حرجة (فئة أ) | `critical` | `>= 70` | `bg-rose-100 text-rose-800 border-rose-200` |
| أولوية عالية (فئة ب) | `high` | `45 - 69` | `bg-amber-100 text-amber-800 border-amber-200` |
| أولوية متوسطة (فئة ج) | `medium` | `25 - 44` | `bg-sky-100 text-sky-800 border-sky-200` |
| أولوية عادية (فئة د) | `normal` | `< 25` | `bg-slate-100 text-slate-700 border-slate-200` |
