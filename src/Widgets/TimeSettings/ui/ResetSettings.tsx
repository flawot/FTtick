import { invoke } from "@tauri-apps/api/core";
import { SettingsState } from "../../../Shared/model/types";

interface IProps {
  setSettings: (data: SettingsState) => void;
}

export const ResetSettings = ({ setSettings }: IProps) => {
  const resetSettings = async () => {
    await invoke("reset_settings");

    await invoke<SettingsState>("get_settings")
      .then(setSettings)
      .catch(console.error);
  };

  return (
    <button
      className="bg-surface min-[320px]:text-lg mt-5 duration-100 hover:scale-110 active:scale-100 text-foreground font-display px-6 py-2 rounded-full"
      onClick={() => resetSettings()}
    >
      Сброс настроек
    </button>
  );
};
