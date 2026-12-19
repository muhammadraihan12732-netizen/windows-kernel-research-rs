import { useEffect, useRef } from "react";
import type { AnalysisEvent } from "../types/events";
import { subscribeAnalysis } from "../services/events";

/**
 * Subscribes to analysis events for the lifetime of the component.
 * The handler is stored in a ref so callers do not need to memoize it.
 */
export function useEventSubscription(handler: (event: AnalysisEvent) => void): void {
  const handlerRef = useRef(handler);
  handlerRef.current = handler;

  useEffect(() => {
    let active = true;
    let unsubscribe: (() => void) | undefined;

    subscribeAnalysis((event) => handlerRef.current(event))
      .then((stop) => {
        if (active) {
          unsubscribe = stop;
        } else {
          stop();
        }
      })
      .catch((error) => {
        console.error("Failed to subscribe to analysis events", error);
      });

    return () => {
      active = false;
      unsubscribe?.();
    };
  }, []);
}
