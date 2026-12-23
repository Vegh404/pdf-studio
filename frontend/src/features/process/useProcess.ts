import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  errorMessage,
  getJob,
  startProcess,
  type JobDetail,
  type ProcessOptions,
} from '../../lib/api';

const isBusy = (status: string | undefined) => status === 'queued' || status === 'processing';

/** Memulai proses dan memantau hasilnya. Pulih sendiri setelah halaman dimuat ulang. */
export function useProcess(jobId: string | null) {
  const client = useQueryClient();
  const key = ['job', jobId];
  const query = useQuery({
    queryKey: key,
    queryFn: () => getJob(jobId ?? ''),
    enabled: jobId !== null,
    staleTime: Infinity,
    gcTime: 0,
    retry: false,
    refetchInterval: ({ state }) => (isBusy(state.data?.job.status) ? 1000 : false),
  });
  const mutation = useMutation({
    mutationFn: async (options: ProcessOptions) => {
      await client.cancelQueries({ queryKey: key });
      return startProcess(jobId ?? '', options);
    },
    onSuccess: (job) => client.setQueryData<JobDetail>(key, { job, files: [] }),
  });

  const job = query.data?.job;
  const failure = mutation.error ?? (job?.status === 'failed' ? job.error : null);
  const finished = mutation.isSuccess && job?.status === 'completed';
  return {
    busy: mutation.isPending || isBusy(job?.status),
    queued: job?.status === 'queued',
    progress: job?.progress ?? null,
    report: job?.report ?? null,
    error: failure ? errorMessage(failure) : null,
    results: job?.status === 'completed' ? (query.data?.files ?? []) : [],
    /** Permintaan dari halaman ini yang hasilnya sudah jadi. */
    completed: finished ? mutation.variables : null,
    start: (options: ProcessOptions) => mutation.mutate(options),
  };
}
