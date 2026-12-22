package fr.utilitymod.mixin;

import fr.utilitymod.UtilityModClient;
import net.minecraft.client.Camera;
import net.minecraft.world.level.material.FogType;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/**
 * Keeps shader-side underwater/lava fog disabled while Utility Mod's Fog
 * toggle is enabled. Minecraft 26.4 exposes the camera fog classification
 * through getFogType().
 */
@Mixin(Camera.class)
public abstract class CameraMixin {
    @Inject(method = "getFogType", at = @At("RETURN"), cancellable = true, require = 0)
    private void utilitymod$clearFluidFog(CallbackInfoReturnable<FogType> cir) {
        if (UtilityModClient.noFog) {
            FogType fluid = cir.getReturnValue();
            if (fluid == FogType.WATER || fluid == FogType.LAVA) {
                cir.setReturnValue(FogType.NONE);
            }
        }
    }
}
