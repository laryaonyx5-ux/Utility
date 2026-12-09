package fr.utilitymod.mixin;

import fr.utilitymod.UtilityModClient;
import net.minecraft.client.Camera;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.renderer.fog.FogData;
import net.minecraft.client.renderer.fog.FogRenderer;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/**
 * Removes the fog distances and fluid-fog color while the Fog toggle is enabled.
 * setupFog covers the environment-specific setup; updateBuffer reapplies the
 * override immediately before FogRenderer uploads the selected FogData.
 */
@Mixin(value = FogRenderer.class, priority = 1200)
public abstract class FogMixin {
    private static final float FOG_START = 0.0F;
    private static final float FOG_END = 1.0E9F;

    private static void utilitymod$removeFog(FogData fog) {
        fog.environmentalStart = FOG_START;
        fog.environmentalEnd = FOG_END;
        fog.renderDistanceStart = FOG_START;
        fog.renderDistanceEnd = FOG_END;
        fog.skyEnd = FOG_END;
        fog.cloudEnd = FOG_END;

        // Fluid fog also supplies a tint; make its alpha fully transparent.
        if (fog.color != null) {
            fog.color.w = 0.0F;
        }
    }

    @Inject(method = "setupFog", at = @At("RETURN"), require = 1)
    private void utilitymod$setupFog(
            Camera camera,
            int renderDistanceInChunks,
            DeltaTracker deltaTracker,
            float darkenWorldAmount,
            ClientLevel level,
            boolean shouldCreateBossFog,
            CallbackInfoReturnable<FogData> cir
    ) {
        if (UtilityModClient.noFog) {
            FogData fog = cir.getReturnValue();
            if (fog != null) {
                utilitymod$removeFog(fog);
            }
        }
    }

    @Inject(
            method = "updateBuffer(Lnet/minecraft/client/renderer/fog/FogData;)V",
            at = @At("HEAD"),
            require = 1
    )
    private void utilitymod$updateBuffer(FogData fog, CallbackInfo ci) {
        if (UtilityModClient.noFog && fog != null) {
            utilitymod$removeFog(fog);
        }
    }
}
