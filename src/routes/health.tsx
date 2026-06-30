import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { appVersion, getActiveEnv } from "@/lib/api-client";

export const Route = createFileRoute("/health")({
  component: HealthPage,
});

function HealthPage() {
  const version = useQuery({
    queryKey: ["appVersion"],
    queryFn: appVersion,
  });
  const env = useQuery({
    queryKey: ["activeEnv"],
    queryFn: getActiveEnv,
  });

  return (
    <div className="min-h-screen p-8 flex flex-col gap-4">
      <h1 className="text-2xl font-bold">Health Check</h1>
      <Card className="max-w-md">
        <CardHeader>
          <CardTitle>Tauri IPC</CardTitle>
          <CardDescription>Backend health (Stage B verification)</CardDescription>
        </CardHeader>
        <CardContent>
          <p>
            App version: <strong>{version.isLoading ? "..." : (version.data ?? "?")}</strong>
          </p>
          <p>
            Active env: <strong>{env.isLoading ? "..." : (env.data ?? "?")}</strong>
          </p>
          {version.error instanceof Error && (
            <p className="text-red-500">version error: {version.error.message}</p>
          )}
          {env.error instanceof Error && (
            <p className="text-red-500">env error: {env.error.message}</p>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
