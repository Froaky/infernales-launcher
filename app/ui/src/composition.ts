/**
 * Builds the stores once and shares them. This is the only place that decides which store
 * talks to which; components import what they need from here.
 */
import { AccountStore } from './features/account/account.store.svelte';
import { DeleteInstanceStore } from './features/delete-instance/delete-instance.store.svelte';
import { GameConsoleStore } from './features/game-console/game-console.store.svelte';
import { InstanceActionsStore } from './features/instance-actions/instance-actions.store.svelte';
import { suggestCopyName } from './features/instance-actions/copy-name';
import { InstanceSettingsStore } from './features/instance-settings/instance-settings.store.svelte';
import { LibraryStore } from './features/library/library.store.svelte';
import { InstalledModsStore } from './features/mods/installed-mods.store.svelte';
import { InstallTrayStore } from './features/mods/install-tray.store.svelte';
import { ModSearchStore } from './features/mods/mod-search.store.svelte';
import { ModsStore } from './features/mods/mods.store.svelte';
import { HardwareStore } from './features/my-pc/hardware.store.svelte';
import { TuningStore } from './features/my-pc/tuning.store.svelte';
import { NewInstanceStore } from './features/new-instance/new-instance.store.svelte';
import { PlayStore } from './features/play/play.store.svelte';
import { SettingsStore } from './features/settings/settings.store.svelte';
import { setLocale, t } from './lib/i18n';
import { NavigationStore } from './lib/stores/navigation.svelte';

/** The open section of the app. */
export const navigation = new NavigationStore();

/** The offline account and its dialog. */
export const account = new AccountStore();

/** The list of instances. */
export const library = new LibraryStore();

/** The output of the games. */
export const gameConsole = new GameConsoleStore();

/** The play flow; asks for an account when missing and refreshes "last played" when a game opens. */
export const play = new PlayStore(
  (afterSave) => account.openDialog(afterSave),
  undefined,
  () => void library.refresh(),
);

/** The delete confirmation; a busy instance cannot be deleted. */
export const deleteInstance = new DeleteInstanceStore(
  (instanceId) => play.isBusy(instanceId),
  () => void library.refresh(),
);

/** The mods installed in the selected instance, and how many mods each instance has. */
export const installedMods = new InstalledModsStore();

/** The search of mods for the selected instance. */
export const modSearch = new ModSearchStore();

/** What "to install" shows; after an installation the list of installed mods is read again. */
export const modTray: InstallTrayStore = new InstallTrayStore(
  (recipeId) => mods.recipeSlugs(recipeId),
  (_instanceId, outcome) => {
    if (outcome === 'completed') void installedMods.load();
  },
);

/** The Mods tab; "create an instance with mods" opens the new instance screen already on mods. */
export const mods: ModsStore = new ModsStore(
  () => library.instances,
  { search: modSearch, tray: modTray, installed: installedMods },
  () => newInstance.open('mods'),
);

/** The computer of the "Mi PC" tab; a correction makes the recommendation be calculated again. */
export const hardware = new HardwareStore(() => void tuning.reload());

/**
 * The recommendation of "Mi PC" for one instance. Applying shows the new values in the library; a
 * recipe of performance mods continues in the Mods tab, whose tray asks for the confirmation.
 */
export const tuning: TuningStore = new TuningStore(
  () => library.instances,
  (instanceId) => void library.refresh(instanceId),
  (instanceId, recipeId) => {
    mods.openFor(instanceId, 'recipes');
    void modTray.chooseRecipe(recipeId);
    navigation.go('mods');
  },
);

/**
 * The new instance screen. It asks for the player name when there is no account yet; the new
 * instance is selected in the library and, by default, the game starts at once.
 */
export const newInstance = new NewInstanceStore(
  () => t('new_instance.default_name'),
  { hasAccount: () => account.account !== null, remember: (saved) => account.remember(saved) },
  (instance, intent) => {
    const isInLibrary = library.refresh(instance.id);
    if (intent === 'play') {
      void play.play(instance.id);
      return;
    }
    // The tab opens once the library knows the instance, so it never picks another one meanwhile.
    void isInLibrary.then(() => {
      mods.openFor(instance.id, 'recipes');
      navigation.go('mods');
    });
  },
);

/** The launcher settings; choosing a language changes the interface at once. */
export const settings = new SettingsStore(setLocale);

/** The most characters of an instance name; the same limit the core enforces (`max_name_length`). */
const INSTANCE_NAME_MAX_LENGTH = 32;

/** The memory, JVM arguments and window of the selected instance. */
export const instanceSettings = new InstanceSettingsStore((instance) => void library.refresh(instance.id));

/** Rename, duplicate, repair and open folders; a copy is selected in the library once it exists. */
export const instanceActions = new InstanceActionsStore(
  (instanceId) => play.isBusy(instanceId),
  (name) => suggestCopyName(name, t('instance_actions.copy_suffix'), INSTANCE_NAME_MAX_LENGTH),
  (instance) => void library.refresh(instance.id),
  (instanceId) => void play.repair(instanceId),
);
