package fr.utilitymod.mixin;

import com.mojang.blaze3d.buffers.GpuBuffer;
import com.mojang.blaze3d.buffers.GpuBufferSlice;
import fr.utilitymod.UtilityModClient;
import net.minecraft.client.Camera;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.renderer.fog.FogData;
import net.minecraft.client.renderer.fog.FogRenderer;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/**
 * Disables every vanilla fog buffer while the No Fog toggle is enabled.
 * The empty buffer is Minecraft's own no-fog buffer and bypasses environmental,
 * fluid, sky, cloud, and render-distance fog in the shaders.
 */
@Mixin(value = FogRenderer.class, priority = 1200)
public abstract class FogMixin {
    private static final float FOG_START = 0.0F;
    private static final float FOG_END = Float.MAX_VALUE;

    @Shadow
    @Final
    private GpuBuffer emptyBuffer;

    private static void utilitymod$removeFog(FogData fog) {
        fog.environmentalStart = FOG_START;
        fog.environmentalEnd = FOG_END;
        fog.renderDistanceStart = FOG_START;
        fog.renderDistanceEnd = FOG_END;
        fog.skyEnd = FOG_END;
        fog.cloudEnd = FOG_END;

        if (fog.color != null) {
            fog.color.set(0.0F, 0.0F, 0.0F, 0.0F);
        }
    }

    @Inject(method = "getBuffer", at = @At("HEAD"), cancellable = true, require = 1)
    private void utilitymod$useEmptyFogBuffer(
            FogRenderer.FogMode mode,
            CallbackInfoReturnable<GpuBufferSlice> cir
    ) {
        if (UtilityModClient.noFog) {
            cir.setReturnValue(emptyBuffer.slice(0L, FogRenderer.FOG_UBO_SIZE));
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
