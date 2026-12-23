import { useQuery } from '@tanstack/react-query';
import { apiGet, type ToolList } from '../../lib/api';

export function useTools() {
  return useQuery({
    queryKey: ['tools'],
    queryFn: ({ signal }) => apiGet<ToolList>('/tools', signal),
  });
}
