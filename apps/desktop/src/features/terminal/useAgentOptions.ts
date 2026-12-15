import { useEffect, useMemo, useState } from "react";
import { agentIpc, errorDetail, type Agent, type CapabilityReport } from "../../lib/ipc";
import { effortChoices, modelChoices, planAvailable } from "./options";

/**
 * Models, effort levels and Plan mode as the installed CLI reports them,
 * for one agent and account. Nothing is offered that the CLI did not list.
 */
export function useAgentOptions(agent: Agent, account: string | null, model: string | null) {
  const [report, setReport] = useState<CapabilityReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let current = true;
    setReport(null);
    setError(null);
    agentIpc.capabilities(agent, account).then(
      (value) => current && setReport(value),
      (reason) => current && setError(errorDetail(reason)),
    );
    return () => {
      current = false;
    };
  }, [agent, account]);
  const caps = report?.capabilities ?? null;
  const models = useMemo(() => modelChoices(caps), [caps]);
  const efforts = useMemo(() => effortChoices(caps, model), [caps, model]);
  return { report, error, models, efforts, canPlan: planAvailable(caps), loading: !report && !error };
}
