import {
  ApiError,
  getSettings,
  updateSettings,
  type LanguageDto,
  type OnGameStartDto,
  type SettingsDto,
} from '../../lib/api';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface SettingsApi {
  getSettings(): Promise<SettingsDto>;
  updateSettings(settings: SettingsDto): Promise<SettingsDto>;
}

/** The choices of "When the game opens", in the order they are shown. */
export const ON_GAME_START_OPTIONS: readonly OnGameStartDto[] = ['keep_open', 'minimize', 'close'];

/** The languages the player can choose, in the order they are shown. */
export const LANGUAGES: readonly LanguageDto[] = ['es', 'en'];

const FALLBACK: SettingsDto = { language: 'es', on_game_start: 'keep_open' };

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/**
 * The settings of the launcher. The language is applied the moment it is chosen and saved
 * afterwards; if saving fails the screen goes back to the saved language and says why.
 */
export class SettingsStore {
  /** The last settings the core confirmed (or the defaults before it answered). */
  saved = $state<SettingsDto>(FALLBACK);
  isSaving = $state(false);
  error = $state<ApiError | null>(null);

  /** @param applyLanguage Changes the language of the interface right away. */
  constructor(
    private readonly applyLanguage: (language: LanguageDto) => void,
    private readonly api: SettingsApi = { getSettings, updateSettings },
  ) {}

  /** Reads the saved settings and applies their language; the core falls back to defaults by itself. */
  async load(): Promise<void> {
    try {
      this.saved = await this.api.getSettings();
    } catch (failure) {
      this.error = toApiError(failure);
    }
    this.applyLanguage(this.saved.language);
  }

  /** Switches the language of the interface now and saves the choice. */
  async setLanguage(language: LanguageDto): Promise<void> {
    if (this.isSaving || language === this.saved.language) return;
    this.applyLanguage(language);
    await this.save({ ...this.saved, language });
  }

  /** Saves what happens to the launcher window when a game opens. */
  async setOnGameStart(onGameStart: OnGameStartDto): Promise<void> {
    if (this.isSaving || onGameStart === this.saved.on_game_start) return;
    await this.save({ ...this.saved, on_game_start: onGameStart });
  }

  private async save(next: SettingsDto): Promise<void> {
    this.isSaving = true;
    this.error = null;
    try {
      this.saved = await this.api.updateSettings(next);
    } catch (failure) {
      this.error = toApiError(failure);
      this.applyLanguage(this.saved.language);
    } finally {
      this.isSaving = false;
    }
  }
}
