import { useState } from 'react';
import { useAdminText } from '../../lib/i18n/admin';
import type { Activity, Page } from './api';
import { Empty, Loaded, Pager, Table, useAdminData, useDateTime } from './parts';

export function ActivityTab() {
  const a = useAdminText();
  const dateTime = useDateTime();
  const [page, setPage] = useState(1);
  const query = useAdminData<Page<Activity>>(`/activity?page=${page}`);
  const actions: Record<string, string> = a.actions;
  return (
    <Loaded query={query}>
      {(data) =>
        data.items.length === 0 ? (
          <Empty>{a.noActivity}</Empty>
        ) : (
          <>
            <Table
              label={a.tabs.activity}
              columns={[a.columns.last, a.columns.actor, a.columns.action, a.columns.detail]}
              rows={data.items.map(({ id, username, action, metadata, created_at }) => {
                const { before, after } = metadata;
                return {
                  key: id,
                  cells: [
                    dateTime(created_at),
                    username ?? a.deletedAccount,
                    actions[action] ?? action,
                    before && after
                      ? `${a.change(before.max_upload_mb, before.retention_minutes)} → ${a.change(after.max_upload_mb, after.retention_minutes)}`
                      : '–',
                  ],
                };
              })}
            />
            <Pager page={page} data={data} onChange={setPage} />
          </>
        )
      }
    </Loaded>
  );
}
