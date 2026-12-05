import { createContext, useContext, useEffect, useMemo, useRef, useState } from "react";
import { TauriTypes } from "$types";
import api from "../api";
import { invoke } from "@tauri-apps/api/core";
import { useTauriEvent } from "../hooks/useTauriEvent.hook";
export type LiveScraperContextProps = {
  is_running: boolean;
  message?: { i18nKey: string; values: {} };
};
export type LiveScraperContextProviderProps = {
  children: React.ReactNode;
};

export const LiveScraperContext = createContext<LiveScraperContextProps>({
  is_running: false,
  message: undefined,
});

export const useLiveScraperContext = () => useContext(LiveScraperContext);

export function LiveScraperContextProvider({ children }: LiveScraperContextProviderProps) {
  const [is_running, setIsRunning] = useState(false);
  const [message, setMessage] = useState<{ i18nKey: string; values: {} } | undefined>(undefined);
  const countdownRef = useRef<ReturnType<typeof setInterval> | undefined>(undefined);

  const InitializeApp = async () => {
    const data = await api.live_scraper.get_state();
    setIsRunning(data.is_running);
  };

  const clearCountdown = () => {
    if (countdownRef.current) clearInterval(countdownRef.current);
    countdownRef.current = undefined;
  };

  const handleMessage = (message: { i18nKey: string; values: Record<string, any> } | undefined) => {
    clearCountdown();
    if (message && (message.i18nKey.endsWith("rate_limited") || message.i18nKey.endsWith("cooldown"))) {
      let seconds = parseInt(message.values.seconds, 10);
      setMessage({ ...message, values: { ...message.values, seconds } });
      countdownRef.current = setInterval(() => {
        seconds -= 1;
        if (seconds <= 0) {
          clearCountdown();
          setMessage(undefined);
          return;
        }
        setMessage((prev) => (prev ? { ...prev, values: { ...prev.values, seconds } } : prev));
      }, 1000);
      return;
    }
    setMessage(message && message.i18nKey !== "" ? message : undefined);
  };

  const handleRunningState = (isRunning: boolean) => {
    setIsRunning(isRunning);
    // Message belongs to a run; never carry it into the next one.
    clearCountdown();
    setMessage(undefined);
  };

  useEffect(() => clearCountdown, []);

  // Hook on tauri events from rust side
  useTauriEvent(TauriTypes.Events.OnLiveScraperMessage, handleMessage, []);
  useTauriEvent(TauriTypes.Events.UpdateLiveScraperRunningState, handleRunningState, []);

  // Get initial state
  useEffect(() => {
    invoke("initialized")
      .then((wasInitialized) => wasInitialized && InitializeApp())
      .catch((e) => console.error("Error checking initialization:", e));
  }, []);

  const contextValue = useMemo(() => ({ is_running, message }), [is_running, message]);

  return <LiveScraperContext.Provider value={contextValue}>{children}</LiveScraperContext.Provider>;
}
