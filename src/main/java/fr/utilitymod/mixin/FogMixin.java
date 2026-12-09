package fr.utilitymod.mixin;

import fr.utilitymod.UtilityModClient;
import net.minecraft.client.renderer.fog.FogData;
import net.minecraft.client.renderer.fog.FogRenderer;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/**
 * Désactive le brouillard environnemental et de distance lorsque Fog est actif.
 * En 26.4, FogData est le nom Mojang de l'état de rendu du brouillard
 * (FogRenderState dans les mappings Yarn).
 */
@Mixin(FogRenderer.class)
public abstract class FogMixin {
    private static final float FOG_START = 0.0F;
    private static final float FOG_END = 1.0E30F;

    private static void utilitymod$clear(FogData fog) {
        fog.environmentalStart = FOG_START;
        fog.environmentalEnd = FOG_END;
        fog.renderDistanceStart = FOG_START;
        fog.renderDistanceEnd = FOG_END;
        fog.skyEnd = FOG_END;
        fog.cloudEnd = FOG_END;

        // Neutralise aussi l'opacité du voile coloré appliqué sous l'eau et la lave.
        if (fog.color != null) {
            fog.color.w = 0.0F;
        }
    }

    @Inject(method = "setupFog", at = @At("RETURN"), require = 1)
    private void utilitymod$setupFog(CallbackInfoReturnable<FogData> cir) {
        if (UtilityModClient.noFog && cir.getReturnValue() != null) {
            utilitymod$clear(cir.getReturnValue());
        }
    }

    @Inject(method = "updateBuffer(Lnet/minecraft/client/renderer/fog/FogData;)V", at = @At("HEAD"), require = 1)
    private void utilitymod$updateBuffer(FogData fog, CallbackInfo ci) {
        if (UtilityModClient.noFog && fog != null) {
            utilitymod$clear(fog);
        }
    }
}
