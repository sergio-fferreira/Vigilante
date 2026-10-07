import React from "react";
import { Route, Routes } from "react-router-dom";
import { AppRootProps } from "@grafana/data";
import { ROUTES } from "../../constants";

const Main = React.lazy(() => import("../../pages/Main"));
const Incidents = React.lazy(() => import("../../pages/Incidents"));
const Incident = React.lazy(() => import("../../pages/Incident"));
const Rules = React.lazy(() => import("../../pages/Rules"));

function App(props: AppRootProps) {
  return (
    <Routes>
      <Route path={ROUTES.Incidents} element={<Incidents />} />
      <Route path={`${ROUTES.Incidents}/:id`} element={<Incident />} />
      <Route path={ROUTES.Rules} element={<Rules />} />
      <Route path="*" element={<Main />} />
    </Routes>
  );
}

export default App;
