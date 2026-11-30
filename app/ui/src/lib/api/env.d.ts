/** Environment variables the API module reads (see `index.ts`). */
interface ImportMetaEnv {
  /** `1` answers every command from the in-memory simulation (development only). */
  readonly VITE_MOCK_API?: string;
}
