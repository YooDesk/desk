// Read-only H.264 capability query against the NVIDIA adapter owning the primary output.
// Capability declarations do not prove usable encoded output or recovery behavior.
#include <windows.h>
#include <d3d11.h>
#include <dxgi1_2.h>
#include <wrl/client.h>
#include <cstdio>
#include "nvEncodeAPI.h"

using Microsoft::WRL::ComPtr;
struct Library {
  HMODULE handle = nullptr;
  ~Library() { if (handle) FreeLibrary(handle); }
};
struct Session {
  NV_ENCODE_API_FUNCTION_LIST *api;
  void *handle = nullptr;
  ~Session() { if (handle) api->nvEncDestroyEncoder(handle); }
};
static int fail(const char *stage, long status) {
  printf("{\"passed\":false,\"stage\":\"%s\",\"status\":%ld}\n",stage,status);
  return 1;
}

int main() {
  Library library;
  library.handle = LoadLibraryExW(L"nvEncodeAPI64.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
  if (!library.handle) return fail("load-system-nvenc", GetLastError());
  using Create = NVENCSTATUS (NVENCAPI *)(NV_ENCODE_API_FUNCTION_LIST *);
  using Maximum = NVENCSTATUS (NVENCAPI *)(uint32_t *);
  auto create = reinterpret_cast<Create>(GetProcAddress(library.handle,"NvEncodeAPICreateInstance"));
  auto maximum = reinterpret_cast<Maximum>(GetProcAddress(library.handle,"NvEncodeAPIGetMaxSupportedVersion"));
  if (!create || !maximum) return fail("nvenc-entrypoints", GetLastError());
  uint32_t version = 0;
  auto status = maximum(&version);
  if (status != NV_ENC_SUCCESS) return fail("maximum-api", status);
  if (version < ((NVENCAPI_MAJOR_VERSION << 4) | NVENCAPI_MINOR_VERSION))
    return fail("driver-api-too-old", version);
  NV_ENCODE_API_FUNCTION_LIST api{};
  api.version = NV_ENCODE_API_FUNCTION_LIST_VER;
  status = create(&api);
  if (status != NV_ENC_SUCCESS) return fail("create-function-table", status);

  ComPtr<IDXGIFactory1> factory;
  auto hr = CreateDXGIFactory1(IID_PPV_ARGS(factory.GetAddressOf()));
  if (FAILED(hr)) return fail("dxgi-factory", hr);
  ComPtr<IDXGIAdapter1> selected;
  unsigned count = 0, primaryOwners = 0;
  const HMONITOR primary = MonitorFromPoint(POINT{0,0},MONITOR_DEFAULTTOPRIMARY);
  for (unsigned index = 0;;index++) {
    ComPtr<IDXGIAdapter1> adapter;
    hr = factory->EnumAdapters1(index, adapter.GetAddressOf());
    if (hr == DXGI_ERROR_NOT_FOUND) break;
    if (FAILED(hr)) return fail("enumerate-adapters", hr);
    DXGI_ADAPTER_DESC1 desc{};
    hr = adapter->GetDesc1(&desc);
    if (FAILED(hr)) return fail("adapter-description", hr);
    if (desc.VendorId == 0x10de && !(desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE)) {
      count++;
      bool ownsPrimary = false;
      for (unsigned outputIndex=0;;outputIndex++) {
        ComPtr<IDXGIOutput> output;
        hr=adapter->EnumOutputs(outputIndex,output.GetAddressOf());
        if(hr==DXGI_ERROR_NOT_FOUND)break;
        if(FAILED(hr))return fail("enumerate-outputs",hr);
        DXGI_OUTPUT_DESC outputDesc{};
        hr=output->GetDesc(&outputDesc);
        if(FAILED(hr))return fail("output-description",hr);
        ownsPrimary |= outputDesc.AttachedToDesktop && outputDesc.Monitor==primary;
      }
      if(ownsPrimary){primaryOwners++;selected=adapter;}
    }
  }
  if (primaryOwners != 1) return fail("fixture-requires-unique-nvidia-primary-owner", primaryOwners);
  ComPtr<ID3D11Device> device;
  ComPtr<ID3D11DeviceContext> context;
  hr = D3D11CreateDevice(selected.Get(),D3D_DRIVER_TYPE_UNKNOWN,nullptr,0,nullptr,0,
    D3D11_SDK_VERSION,device.GetAddressOf(),nullptr,context.GetAddressOf());
  if (FAILED(hr)) return fail("create-d3d11-device", hr);

  Session session{&api};
  NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS open{};
  open.version = NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS_VER;
  open.apiVersion = NVENCAPI_VERSION;
  open.deviceType = NV_ENC_DEVICE_TYPE_DIRECTX;
  open.device = device.Get();
  status = api.nvEncOpenEncodeSessionEx(&open,&session.handle);
  if (status != NV_ENC_SUCCESS) return fail("open-query-session", status);

  struct Query { const char *name; NV_ENC_CAPS capability; };
  const Query queries[] = {
    {"maxTemporalLayers",NV_ENC_CAPS_NUM_MAX_TEMPORAL_LAYERS},
    {"hierarchicalP",NV_ENC_CAPS_SUPPORT_HIERARCHICAL_PFRAMES},
    {"temporalSvc",NV_ENC_CAPS_SUPPORT_TEMPORAL_SVC},
    {"maxLtrFrames",NV_ENC_CAPS_NUM_MAX_LTR_FRAMES},
    {"intraRefresh",NV_ENC_CAPS_SUPPORT_INTRA_REFRESH},
    {"singleSliceIntraRefresh",NV_ENC_CAPS_SINGLE_SLICE_INTRA_REFRESH},
    {"referenceInvalidation",NV_ENC_CAPS_SUPPORT_REF_PIC_INVALIDATION},
  };
  bool passed = true;
  printf("{\"scope\":\"primary-output H264 driver declarations, not encoded-stream validation\",\"nvidiaAdapters\":%u,\"maximumApi\":%u,\"capabilities\":{",count,version);
  bool first = true;
  for (const auto &query : queries) {
    NV_ENC_CAPS_PARAM params{};
    params.version = NV_ENC_CAPS_PARAM_VER;
    params.capsToQuery = query.capability;
    int value = -1;
    status = api.nvEncGetEncodeCaps(session.handle,NV_ENC_CODEC_H264_GUID,&params,&value);
    passed &= status == NV_ENC_SUCCESS;
    printf("%s\"%s\":{\"status\":%d,\"value\":%d}",first?"":",",query.name,status,value);
    first = false;
  }
  printf("},\"passed\":%s}\n",passed?"true":"false");
  return passed?0:1;
}
