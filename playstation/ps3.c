#include <stdbool.h>
#include <sysmodule/sysmodule.h>
#ifdef PPC_HEADER_CHECK
// The host's musl select definitions conflict with PSL1GHT's newlib ones.
s32 netInitialize(void);
s32 netDeinitialize(void);
#else
#include <net/net.h>
#endif

static bool owned;

bool ps3_network_start(void) {
    s32 result = sysModuleLoad(SYSMODULE_NET);
    owned = result == SYSMODULE_OK;
    if (!owned && (u32)result != SYSMODULE_ERR_DUPLICATE)
        return false;
    if (netInitialize() == 0)
        return true;
    if (owned)
        sysModuleUnload(SYSMODULE_NET);
    return false;
}

void ps3_network_stop(void) {
    netDeinitialize();
    if (owned)
        sysModuleUnload(SYSMODULE_NET);
}
