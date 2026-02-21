# Heartbeat Tasks

## Every 4 Hours: Consolidated Digest

1. Recall all signals stored since the last digest:
   ```
   memory_recall("pending_digest", limit=100)
   ```
2. Group signals by primary topic
3. For each topic group, synthesize a brief narrative summary
4. Compute priority breakdown (HIGH/MEDIUM/LOW/NOISE counts)
5. Format as a consolidated digest
6. Deliver to output Telegram channel
7. Save as markdown to `briefs/digest-YYYYMMDD-HHMMSS.md`
8. Mark processed signals:
   ```
   memory_store("digested:{signal_id}", tag="digest:{timestamp}")
   ```

## Daily at 00:00 UTC: 24-Hour Summary

1. Recall all signals from the past 24 hours
2. Identify top 3 narratives by signal volume and priority
3. Generate a concise daily intelligence summary
4. Include signal counts, priority breakdown, and key developments
5. Deliver to output Telegram channel
6. Save as markdown to `briefs/daily-YYYYMMDD.md`
