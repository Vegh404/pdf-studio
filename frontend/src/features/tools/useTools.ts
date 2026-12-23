import { useQuery } from '@tanstack/react-query';
import { apiGet, type ToolList } from '../../lib/api';

export function useTools() {
  return useQuery({
    queryKey: ['tools'],
    queryFn: ({ signal }) => apiGet<ToolList>('/tools', signal),
  });
}

const DEFAULT_RETENTION = 30;

/** Masa simpan yang sedang berlaku; admin bisa memperpendeknya. */
export const useRetention = () => useTools().data?.limits.retention_minutes ?? DEFAULT_RETENTION;
